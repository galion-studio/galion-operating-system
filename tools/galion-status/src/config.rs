//! A small reader for the `services.toml` subset this tool writes.
//!
//! Strings, integers, `true`, and `false` are the only values. There is no
//! include and no table nesting beyond `[[service]]` and `[[file]]`.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalog {
    pub entries: Vec<Entry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Http(HttpRow),
    File(FileRow),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpRow {
    pub id: String,
    pub name: String,
    pub port: u16,
    pub path: String,
    pub link: String,
    pub test: String,
    pub horbm: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileRow {
    pub id: String,
    pub name: String,
    pub path: String,
    pub test: String,
}

impl Entry {
    pub fn id(&self) -> &str {
        match self {
            Self::Http(row) => &row.id,
            Self::File(row) => &row.id,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Http(row) => &row.name,
            Self::File(row) => &row.name,
        }
    }

    pub fn test_line(&self) -> &str {
        match self {
            Self::Http(row) => &row.test,
            Self::File(row) => &row.test,
        }
    }
}

pub fn parse(text: &str) -> Result<Catalog, String> {
    let mut entries = Vec::new();
    let mut current: Option<Block> = None;
    for (index, raw) in text.lines().enumerate() {
        let line_no = index + 1;
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if line == "[[service]]" || line == "[[file]]" {
            if let Some(block) = current.take() {
                entries.push(finish(block)?);
            }
            current = Some(Block::new(
                if line == "[[service]]" {
                    Kind::Http
                } else {
                    Kind::File
                },
                line_no,
            ));
            continue;
        }
        let Some(block) = current.as_mut() else {
            return Err(format!("line {line_no}: a key is outside a block"));
        };
        let (key, value) = split_kv(line, line_no)?;
        block.set(key, value, line_no)?;
    }
    if let Some(block) = current {
        entries.push(finish(block)?);
    }
    if entries.is_empty() {
        return Err("services.toml has no rows".into());
    }
    let mut seen = Vec::new();
    for entry in &entries {
        if seen.iter().any(|id| id == entry.id()) {
            return Err(format!("duplicate id {}", entry.id()));
        }
        seen.push(entry.id().to_string());
    }
    Ok(Catalog { entries })
}

pub fn load(path: &Path) -> Result<Catalog, String> {
    let text =
        std::fs::read_to_string(path).map_err(|_| format!("could not read {}", path.display()))?;
    parse(&text).map_err(|err| format!("{}: {err}", path.display()))
}

/// The configured path, then its Windows or WSL twin when the spellings differ.
pub fn path_twins(path: &str) -> Vec<PathBuf> {
    let mut out = vec![PathBuf::from(path)];
    let twin = windows_to_wsl(path).or_else(|| wsl_to_windows(path));
    if let Some(twin) = twin {
        let twin = PathBuf::from(twin);
        if twin != out[0] {
            out.push(twin);
        }
    }
    out
}

fn windows_to_wsl(path: &str) -> Option<String> {
    let bytes = path.as_bytes();
    if bytes.len() < 3 || bytes[1] != b':' {
        return None;
    }
    if bytes[2] != b'\\' && bytes[2] != b'/' {
        return None;
    }
    let drive = bytes[0].to_ascii_lowercase();
    if !drive.is_ascii_alphabetic() {
        return None;
    }
    let rest = path[3..].replace('\\', "/");
    Some(format!("/mnt/{}/{}", drive as char, rest))
}

fn wsl_to_windows(path: &str) -> Option<String> {
    let rest = path.strip_prefix("/mnt/")?;
    let bytes = rest.as_bytes();
    if bytes.len() < 2 || bytes[1] != b'/' || !bytes[0].is_ascii_alphabetic() {
        return None;
    }
    let drive = bytes[0].to_ascii_uppercase() as char;
    let tail = rest[2..].replace('/', "\\");
    Some(format!("{drive}:\\{tail}"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Http,
    File,
}

struct Block {
    kind: Kind,
    at: usize,
    id: Option<String>,
    name: Option<String>,
    port: Option<u16>,
    path: Option<String>,
    link: Option<String>,
    test: Option<String>,
    horbm: Option<bool>,
}

impl Block {
    fn new(kind: Kind, at: usize) -> Self {
        Self {
            kind,
            at,
            id: None,
            name: None,
            port: None,
            path: None,
            link: None,
            test: None,
            horbm: None,
        }
    }

    fn set(&mut self, key: &str, value: &str, line: usize) -> Result<(), String> {
        let slot_taken = match key {
            "id" => self.id.is_some(),
            "name" => self.name.is_some(),
            "port" => self.port.is_some(),
            "path" => self.path.is_some(),
            "link" => self.link.is_some(),
            "test" => self.test.is_some(),
            "horbm" => self.horbm.is_some(),
            _ => return Err(format!("line {line}: unknown key {key}")),
        };
        if slot_taken {
            return Err(format!("line {line}: {key} is repeated"));
        }
        match key {
            "id" => self.id = Some(require_id(value, line)?),
            "name" => self.name = Some(require_line(value, line, "name")?),
            "port" => {
                if self.kind != Kind::Http {
                    return Err(format!("line {line}: a file row has no port"));
                }
                self.port = Some(require_port(value, line)?);
            }
            "path" => self.path = Some(require_line(value, line, "path")?),
            "link" => {
                if self.kind != Kind::Http {
                    return Err(format!("line {line}: a file row has no link"));
                }
                self.link = Some(require_line(value, line, "link")?);
            }
            "test" => self.test = Some(require_line(value, line, "test")?),
            "horbm" => {
                if self.kind != Kind::Http {
                    return Err(format!("line {line}: a file row has no horbm flag"));
                }
                self.horbm = Some(require_bool(value, line)?);
            }
            _ => unreachable!("unknown key already returned"),
        }
        Ok(())
    }
}

fn finish(block: Block) -> Result<Entry, String> {
    let at = block.at;
    let id = need(block.id, at, "id")?;
    let name = need(block.name, at, "name")?;
    let path = need(block.path, at, "path")?;
    let test = need(block.test, at, "test")?;
    match block.kind {
        Kind::File => {
            if !absolute_file(&path) {
                return Err(format!("line {at}: file path must be absolute"));
            }
            Ok(Entry::File(FileRow {
                id,
                name,
                path,
                test,
            }))
        }
        Kind::Http => {
            let port = block
                .port
                .ok_or_else(|| format!("line {at}: missing port"))?;
            if !valid_http_path(&path) {
                return Err(format!("line {at}: path must be one absolute HTTP path"));
            }
            let link = match block.link {
                Some(link) => {
                    if !valid_link(&link, port) {
                        return Err(format!("line {at}: link must be http://127.0.0.1:{port}/"));
                    }
                    link
                }
                None => default_link(port, &path),
            };
            Ok(Entry::Http(HttpRow {
                id,
                name,
                port,
                path,
                link,
                test,
                horbm: block.horbm.unwrap_or(false),
            }))
        }
    }
}

fn need(value: Option<String>, at: usize, key: &str) -> Result<String, String> {
    value.ok_or_else(|| format!("line {at}: missing {key}"))
}

fn default_link(port: u16, path: &str) -> String {
    if path == "/health" {
        format!("http://127.0.0.1:{port}/")
    } else {
        format!("http://127.0.0.1:{port}{path}")
    }
}

fn valid_http_path(path: &str) -> bool {
    path.starts_with('/')
        && !path.contains("//")
        && path.split('/').all(|part| part != "..")
        && path
            .chars()
            .all(|c| c.is_ascii_graphic() && c != '?' && c != '#' && c != '\\')
}

fn valid_link(link: &str, port: u16) -> bool {
    let prefix = format!("http://127.0.0.1:{port}/");
    link.starts_with(&prefix) && link.chars().all(|c| c.is_ascii_graphic()) && !link.contains('\\')
}

fn absolute_file(path: &str) -> bool {
    if path.chars().any(|c| c.is_control()) {
        return false;
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
    {
        return true;
    }
    path.starts_with('/')
}

fn require_id(value: &str, line: usize) -> Result<String, String> {
    let text = parse_value_string(value, line)?;
    let ok = text.starts_with(|c: char| c.is_ascii_lowercase())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !ok {
        return Err(format!("line {line}: id must be a lowercase name"));
    }
    Ok(text)
}

fn require_line(value: &str, line: usize, key: &str) -> Result<String, String> {
    let text = parse_value_string(value, line)?;
    if text.is_empty() || text.chars().any(|c| c.is_control()) {
        return Err(format!("line {line}: {key} must be one line"));
    }
    Ok(text)
}

fn require_port(value: &str, line: usize) -> Result<u16, String> {
    let text = value.trim();
    let port: u16 = text
        .parse()
        .map_err(|_| format!("line {line}: port must be 1 to 65535"))?;
    if port == 0 {
        return Err(format!("line {line}: port must be 1 to 65535"));
    }
    Ok(port)
}

fn require_bool(value: &str, line: usize) -> Result<bool, String> {
    match value.trim() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!("line {line}: expected true or false")),
    }
}

fn parse_value_string(value: &str, line: usize) -> Result<String, String> {
    parse_quoted(value.trim()).ok_or_else(|| format!("line {line}: expected a quoted string"))
}

fn parse_quoted(raw: &str) -> Option<String> {
    let mut chars = raw.chars();
    if chars.next() != Some('"') {
        return None;
    }
    let mut out = String::new();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next()? {
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                _ => return None,
            }
        } else if ch == '"' {
            return if chars.next().is_none() {
                Some(out)
            } else {
                None
            };
        } else if ch.is_control() {
            return None;
        } else {
            out.push(ch);
        }
    }
    None
}

fn split_kv(line: &str, line_no: usize) -> Result<(&str, &str), String> {
    let Some(at) = line.find('=') else {
        return Err(format!("line {line_no}: expected key = value"));
    };
    let key = line[..at].trim();
    let value = line[at + 1..].trim();
    if key.is_empty() || value.is_empty() {
        return Err(format!("line {line_no}: expected key = value"));
    }
    if !key
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    {
        return Err(format!("line {line_no}: bad key"));
    }
    Ok((key, value))
}

fn strip_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut index = 0;
    let mut in_string = false;
    let mut escaped = false;
    while index < bytes.len() {
        let ch = bytes[index];
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == b'\\' {
                escaped = true;
            } else if ch == b'"' {
                in_string = false;
            }
        } else if ch == b'"' {
            in_string = true;
        } else if ch == b'#' {
            return &line[..index];
        }
        index += 1;
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_catalog_lists_the_local_rows() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("services.toml");
        let catalog = load(&path).unwrap();
        let http: Vec<(u16, &str, bool)> = catalog
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Http(row) => Some((row.port, row.path.as_str(), row.horbm)),
                Entry::File(_) => None,
            })
            .collect();
        assert_eq!(
            http,
            vec![
                (7881, "/health", true),
                (7882, "/health", true),
                (7883, "/health", true),
                (7884, "/health", true),
                (3015, "/", false),
                (8790, "/", false),
                (8791, "/galionOS", false),
            ]
        );
        let live = match &catalog.entries[0] {
            Entry::Http(row) => row,
            Entry::File(_) => panic!("first row is the live voice port"),
        };
        assert_eq!(live.link, "http://127.0.0.1:7881/");
        let boot = match &catalog.entries[6] {
            Entry::Http(row) => row,
            Entry::File(_) => panic!("boot preview is an http row"),
        };
        assert_eq!(boot.link, "http://127.0.0.1:8791/galionOS");
        match catalog.entries.last().unwrap() {
            Entry::File(row) => {
                assert_eq!(row.path, "G:\\galion\\knowledge-gen\\REPORT.md");
            }
            Entry::Http(_) => panic!("the report is a file row"),
        }
    }

    #[test]
    fn a_foreign_link_is_rejected() {
        let text = r#"
[[service]]
id = "example"
name = "Example"
port = 9
path = "/"
link = "http://example.com/"
test = "Open it."
"#;
        let err = parse(text).unwrap_err();
        assert!(err.contains("127.0.0.1"), "{err}");
    }

    #[test]
    fn windows_and_wsl_paths_are_twins() {
        let twins = path_twins("G:\\galion\\knowledge-gen\\REPORT.md");
        assert_eq!(
            twins,
            vec![
                PathBuf::from("G:\\galion\\knowledge-gen\\REPORT.md"),
                PathBuf::from("/mnt/g/galion/knowledge-gen/REPORT.md"),
            ]
        );
        let back = path_twins("/mnt/g/galion/knowledge-gen/REPORT.md");
        assert_eq!(
            back[1],
            PathBuf::from("G:\\galion\\knowledge-gen\\REPORT.md")
        );
    }
}
