//! One reading of every row in `services.toml`.
//!
//! HTTP rows are `GET` on `127.0.0.1` only. File rows look at the configured
//! path and, when the spelling differs, the Windows or WSL twin. Nothing is started.

use std::fs::File;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::config::{Catalog, Entry, FileRow, HttpRow};
use crate::LOCAL;

pub const POLL_S: u64 = 5;
pub const PROBE_BUDGET: Duration = Duration::from_millis(800);
const BODY_CAP: usize = 8192;
const FILE_CAP: usize = 4096;
const EXCERPT_CHARS: usize = 1200;
const KEY_CAP: usize = 12;
const VALUE_CAP: usize = 160;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub bind: String,
    pub config_path: String,
    pub polled_at: String,
    pub rows: Vec<Row>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub kind: &'static str,
    pub state: &'static str,
    pub latency_ms: Option<u128>,
    pub link: Option<String>,
    pub test: String,
    pub summary: String,
    pub keys: Vec<(String, String)>,
    pub more: String,
}

pub fn take(config: &Path, bind: &str, budget: Duration) -> Result<Snapshot, String> {
    let catalog = crate::config::load(config)?;
    Ok(from_catalog(&catalog, config, bind, budget))
}

pub fn from_catalog(catalog: &Catalog, config: &Path, bind: &str, budget: Duration) -> Snapshot {
    let mut rows = Vec::with_capacity(catalog.entries.len());
    thread::scope(|scope| {
        let handles: Vec<_> = catalog
            .entries
            .iter()
            .map(|entry| scope.spawn(|| probe_entry(entry, budget)))
            .collect();
        for (entry, handle) in catalog.entries.iter().zip(handles) {
            match handle.join() {
                Ok(row) => rows.push(row),
                Err(_) => rows.push(stopped(entry)),
            }
        }
    });
    Snapshot {
        bind: bind.to_string(),
        config_path: config.display().to_string(),
        polled_at: wall_clock(),
        rows,
    }
}

fn stopped(entry: &Entry) -> Row {
    Row {
        id: entry.id().to_string(),
        name: entry.name().to_string(),
        kind: match entry {
            Entry::Http(_) => "http",
            Entry::File(_) => "file",
        },
        state: "down",
        latency_ms: None,
        link: None,
        test: entry.test_line().to_string(),
        summary: "probe stopped".into(),
        keys: Vec::new(),
        more: "latency not measured".into(),
    }
}

fn probe_entry(entry: &Entry, budget: Duration) -> Row {
    match entry {
        Entry::Http(row) => probe_http(row, budget),
        Entry::File(row) => probe_file(row),
    }
}

fn probe_http(row: &HttpRow, budget: Duration) -> Row {
    let started = Instant::now();
    let fetched = fetch(row.port, &row.path, budget);
    let latency_ms = Some(started.elapsed().as_millis());
    let (state, summary, keys, more) = match fetched {
        Fetch::Closed => ("down", "no response".to_string(), Vec::new(), String::new()),
        Fetch::Unreadable => (
            "down",
            "no HTTP response".to_string(),
            Vec::new(),
            String::new(),
        ),
        Fetch::Answer { code, body, cut } => {
            let state = if (200..300).contains(&code) {
                "up"
            } else {
                "down"
            };
            let summary = format!("HTTP {code}");
            let keys = if row.horbm {
                health_keys(&body)
            } else {
                Vec::new()
            };
            let mut more = String::new();
            if (300..400).contains(&code) {
                more.push_str("Redirects are not followed.\n");
            }
            if cut {
                more.push_str("Body cut at 8192 bytes.\n");
            }
            if !body.is_empty() {
                more.push_str(&clip(&body, EXCERPT_CHARS));
                if body.chars().count() > EXCERPT_CHARS {
                    more.push_str("\n...");
                }
            }
            (state, summary, keys, more)
        }
    };
    let mut more_full = format!("GET {} on 127.0.0.1:{}\n{summary}", row.path, row.port);
    if !more.is_empty() {
        more_full.push('\n');
        more_full.push_str(more.trim_end());
    }
    Row {
        id: row.id.clone(),
        name: row.name.clone(),
        kind: "http",
        state,
        latency_ms,
        link: Some(row.link.clone()),
        test: row.test.clone(),
        summary,
        keys,
        more: more_full,
    }
}

fn probe_file(row: &FileRow) -> Row {
    let started = Instant::now();
    let twins = crate::config::path_twins(&row.path);
    let mut found = None;
    for path in &twins {
        match read_prefix(path, FILE_CAP) {
            Ok(read) => {
                found = Some((path.clone(), read));
                break;
            }
            Err(_) => continue,
        }
    }
    let latency_ms = Some(started.elapsed().as_millis());
    let tried = twins
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join("\n");
    match found {
        None => Row {
            id: row.id.clone(),
            name: row.name.clone(),
            kind: "file",
            state: "down",
            latency_ms,
            link: None,
            test: row.test.clone(),
            summary: "file absent".into(),
            keys: Vec::new(),
            more: format!("Looked for\n{tried}"),
        },
        Some((path, read)) => {
            let modified = std::fs::metadata(&path)
                .and_then(|meta| meta.modified())
                .ok()
                .and_then(|time| utc_stamp(time));
            let summary = match &modified {
                Some(stamp) => format!("file present, modified {stamp}"),
                None => "file present, modified not measured".into(),
            };
            let excerpt = match String::from_utf8(read.bytes) {
                Ok(text) => {
                    let mut clipped = clip(&text, EXCERPT_CHARS);
                    if read.cut || text.chars().count() > EXCERPT_CHARS {
                        clipped.push_str("\n...");
                    }
                    clipped
                }
                Err(_) => "File is not text.".into(),
            };
            Row {
                id: row.id.clone(),
                name: row.name.clone(),
                kind: "file",
                state: "up",
                latency_ms,
                link: None,
                test: row.test.clone(),
                summary,
                keys: Vec::new(),
                more: format!("Read {}\n{excerpt}", path.display()),
            }
        }
    }
}

struct Prefix {
    bytes: Vec<u8>,
    cut: bool,
}

fn read_prefix(path: &Path, cap: usize) -> std::io::Result<Prefix> {
    let mut file = File::open(path)?;
    let mut bytes = Vec::new();
    let mut tmp = [0_u8; 1024];
    let mut cut = false;
    while bytes.len() < cap {
        let n = file.read(&mut tmp)?;
        if n == 0 {
            break;
        }
        let room = cap - bytes.len();
        if n > room {
            bytes.extend_from_slice(&tmp[..room]);
            cut = true;
            break;
        }
        bytes.extend_from_slice(&tmp[..n]);
    }
    if !cut {
        let mut extra = [0_u8; 1];
        if file.read(&mut extra)? > 0 {
            cut = true;
        }
    }
    Ok(Prefix { bytes, cut })
}

enum Fetch {
    Closed,
    Unreadable,
    Answer { code: u16, body: String, cut: bool },
}

fn fetch(port: u16, path: &str, timeout: Duration) -> Fetch {
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    if addr.ip() != LOCAL {
        return Fetch::Closed;
    }
    let mut stream = match TcpStream::connect_timeout(&addr, timeout) {
        Ok(stream) => stream,
        Err(_) => return Fetch::Closed,
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let request = format!("GET {path} HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    if stream.write_all(request.as_bytes()).is_err() {
        return Fetch::Unreadable;
    }
    let mut got = Vec::new();
    let mut buf = [0_u8; 1024];
    let mut cut = false;
    loop {
        if got.len() >= BODY_CAP {
            cut = true;
            break;
        }
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                let room = BODY_CAP - got.len();
                if n > room {
                    got.extend_from_slice(&buf[..room]);
                    cut = true;
                    break;
                }
                got.extend_from_slice(&buf[..n]);
            }
        }
    }
    let text = String::from_utf8_lossy(&got);
    let Some(code) = http_code(&text) else {
        return Fetch::Unreadable;
    };
    let body = text
        .split_once("\r\n\r\n")
        .map(|(_, body)| body.to_string())
        .unwrap_or_default();
    Fetch::Answer { code, body, cut }
}

fn http_code(text: &str) -> Option<u16> {
    let status = text.lines().next()?;
    let code = status.split_whitespace().nth(1)?;
    let code = code.parse::<u16>().ok()?;
    Some(code)
}

fn health_keys(body: &str) -> Vec<(String, String)> {
    let Some(fields) = object_fields(body.trim()) else {
        return Vec::new();
    };
    let mut ordered = Vec::new();
    for key in PREFERRED {
        if let Some((_, value)) = fields.iter().find(|(name, _)| name == key) {
            if let Field::Text(text) = value {
                ordered.push(((*key).to_string(), one_line(text)));
            }
        }
    }
    for (name, value) in &fields {
        if ordered.len() >= KEY_CAP {
            break;
        }
        if PREFERRED.contains(&name.as_str()) {
            continue;
        }
        if let Field::Text(text) = value {
            ordered.push((name.clone(), one_line(text)));
        }
    }
    ordered
}

const PREFERRED: &[&str] = &[
    "ok", "status", "service", "name", "version", "mode", "duplex", "ear", "brain", "model",
    "bind", "ready", "error", "detail",
];

fn one_line(text: &str) -> String {
    let flat: String = text
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    let flat = flat.split_whitespace().collect::<Vec<_>>().join(" ");
    clip(&flat, VALUE_CAP)
}

fn clip(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        return text.to_string();
    }
    text.chars().take(max_chars).collect()
}

#[derive(Debug, PartialEq, Eq)]
enum Field {
    Text(String),
    Nested,
}

fn object_fields(body: &str) -> Option<Vec<(String, Field)>> {
    let mut scan = Scan { rest: body };
    scan.skip();
    if !scan.eat('{') {
        return None;
    }
    scan.skip();
    let mut fields = Vec::new();
    if scan.eat('}') {
        scan.skip();
        return if scan.rest.is_empty() {
            Some(fields)
        } else {
            None
        };
    }
    loop {
        scan.skip();
        let key = scan.string()?;
        scan.skip();
        if !scan.eat(':') {
            return None;
        }
        scan.skip();
        let value = scan.value()?;
        fields.push((key, value));
        scan.skip();
        if scan.eat('}') {
            break;
        }
        if !scan.eat(',') {
            return None;
        }
    }
    scan.skip();
    if scan.rest.is_empty() {
        Some(fields)
    } else {
        None
    }
}

struct Scan<'a> {
    rest: &'a str,
}

impl<'a> Scan<'a> {
    fn skip(&mut self) {
        self.rest = self.rest.trim_start();
    }

    fn eat(&mut self, ch: char) -> bool {
        let mut chars = self.rest.chars();
        if chars.next() == Some(ch) {
            self.rest = chars.as_str();
            true
        } else {
            false
        }
    }

    fn string(&mut self) -> Option<String> {
        if !self.eat('"') {
            return None;
        }
        let mut out = String::new();
        loop {
            let ch = self.rest.chars().next()?;
            self.rest = &self.rest[ch.len_utf8()..];
            match ch {
                '"' => return Some(out),
                '\\' => {
                    let esc = self.rest.chars().next()?;
                    self.rest = &self.rest[esc.len_utf8()..];
                    match esc {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'u' => out.push(self.unicode_escape()?),
                        _ => return None,
                    }
                }
                ch if ch.is_control() => return None,
                ch => out.push(ch),
            }
        }
    }

    fn unicode_escape(&mut self) -> Option<char> {
        if self.rest.len() < 4 {
            return None;
        }
        let hex = &self.rest[..4];
        let code = u32::from_str_radix(hex, 16).ok()?;
        self.rest = &self.rest[4..];
        char::from_u32(code)
    }

    fn value(&mut self) -> Option<Field> {
        self.skip();
        let ch = self.rest.chars().next()?;
        match ch {
            '"' => Some(Field::Text(self.string()?)),
            '{' | '[' => {
                self.balanced()?;
                Some(Field::Nested)
            }
            't' => self.word("true").map(|word| Field::Text(word.to_string())),
            'f' => self.word("false").map(|word| Field::Text(word.to_string())),
            'n' => self.word("null").map(|word| Field::Text(word.to_string())),
            '-' | '0'..='9' => self.number().map(|word| Field::Text(word.to_string())),
            _ => None,
        }
    }

    fn word(&mut self, word: &'static str) -> Option<&'static str> {
        if self.rest.starts_with(word) {
            let after = self.rest[word.len()..].chars().next();
            if after.is_some_and(|ch| ch.is_ascii_alphanumeric()) {
                return None;
            }
            self.rest = &self.rest[word.len()..];
            Some(word)
        } else {
            None
        }
    }

    fn number(&mut self) -> Option<&str> {
        let start = self.rest;
        let mut chars = self.rest.chars();
        if chars.next() == Some('-') {
            self.rest = chars.as_str();
        }
        let mut saw_digit = false;
        while let Some(ch) = self.rest.chars().next() {
            if ch.is_ascii_digit() || ch == '.' || ch == 'e' || ch == 'E' || ch == '+' || ch == '-'
            {
                saw_digit = saw_digit || ch.is_ascii_digit();
                self.rest = &self.rest[ch.len_utf8()..];
            } else {
                break;
            }
        }
        if !saw_digit {
            return None;
        }
        let used = start.len() - self.rest.len();
        Some(&start[..used])
    }

    fn balanced(&mut self) -> Option<()> {
        let opening = self.rest.chars().next()?;
        let closing = if opening == '{' { '}' } else { ']' };
        self.rest = &self.rest[opening.len_utf8()..];
        let mut depth = 1;
        let mut in_string = false;
        let mut escaped = false;
        while depth > 0 {
            let ch = self.rest.chars().next()?;
            self.rest = &self.rest[ch.len_utf8()..];
            if in_string {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    in_string = false;
                }
            } else if ch == '"' {
                in_string = true;
            } else if ch == opening {
                depth += 1;
            } else if ch == closing {
                depth -= 1;
            }
        }
        Some(())
    }
}

fn wall_clock() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|dur| utc_from_unix(dur.as_secs()))
        .unwrap_or_else(|| "not measured".into())
}

fn utc_stamp(time: SystemTime) -> Option<String> {
    time.duration_since(UNIX_EPOCH)
        .ok()
        .map(|dur| utc_from_unix(dur.as_secs()))
}

fn utc_from_unix(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let tod = secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    let hour = tod / 3600;
    let minute = (tod % 3600) / 60;
    let second = tod % 60;
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} UTC")
}

/// Days since 1970-01-01 to a civil date. Howard Hinnant, public domain.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let mut year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    if month <= 2 {
        year += 1;
    }
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn unix_epoch_is_the_civil_date() {
        assert_eq!(utc_from_unix(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(utc_from_unix(86_400), "1970-01-02 00:00:00 UTC");
    }

    #[test]
    fn health_object_keeps_scalar_keys_in_order() {
        let body = r#"{"mode":"duplex","ok":true,"ear":{"state":"on"},"bind":"127.0.0.1"}"#;
        let keys = health_keys(body);
        assert_eq!(
            keys,
            vec![
                ("ok".into(), "true".into()),
                ("mode".into(), "duplex".into()),
                ("bind".into(), "127.0.0.1".into()),
            ]
        );
    }

    #[test]
    fn html_is_not_a_health_object() {
        assert!(health_keys("<html></html>").is_empty());
    }

    #[test]
    fn fetch_reads_a_loopback_body_and_ignores_a_redirect() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        thread::spawn(move || {
            let (mut sock, _) = listener.accept().unwrap();
            let mut buf = [0_u8; 512];
            let _ = sock.read(&mut buf);
            let body = "{\"ok\":true}";
            let response = format!(
                "HTTP/1.0 200 OK\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            let _ = sock.write_all(response.as_bytes());
        });
        match fetch(port, "/health", Duration::from_millis(500)) {
            Fetch::Answer { code, body, cut } => {
                assert_eq!(code, 200);
                assert_eq!(body, "{\"ok\":true}");
                assert!(!cut);
            }
            Fetch::Closed | Fetch::Unreadable => panic!("loopback listener refused"),
        }

        let redirect = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = redirect.local_addr().unwrap().port();
        thread::spawn(move || {
            let (mut sock, _) = redirect.accept().unwrap();
            let mut buf = [0_u8; 256];
            let _ = sock.read(&mut buf);
            let _ = sock.write_all(b"HTTP/1.0 302 Found\r\nLocation: http://127.0.0.1/\r\n\r\n");
        });
        match fetch(port, "/", Duration::from_millis(500)) {
            Fetch::Answer { code, .. } => assert_eq!(code, 302),
            Fetch::Closed | Fetch::Unreadable => panic!("redirect listener refused"),
        }
    }

    #[test]
    fn absent_file_is_down_without_a_link() {
        let row = FileRow {
            id: "card-generator".into(),
            name: "Card generator".into(),
            path: "G:\\no\\such\\galion-status-report.md".into(),
            test: "Read the generator report when the file is present.".into(),
        };
        let got = probe_file(&row);
        assert_eq!(got.state, "down");
        assert!(got.link.is_none());
        assert!(got.latency_ms.is_some());
        assert!(got.more.contains("/mnt/g/no/such/galion-status-report.md"));
    }
}
