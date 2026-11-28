//! The status page and the JSON reading beside it.
//!
//! The page draws its own text. It does not load a font, a script, or any other host.

use crate::snapshot::{Row, Snapshot, POLL_S, PROBE_BUDGET};

pub fn page(snap: &Snapshot) -> String {
    let mut out = String::new();
    out.push_str("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n");
    out.push_str("<meta charset=\"utf-8\">\n");
    out.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    out.push_str("<title>Galion status</title>\n<style>\n");
    out.push_str(CSS);
    out.push_str("</style>\n</head>\n<body>\n");
    out.push_str("<a class=\"skip\" href=\"#rows\">Skip to status</a>\n");
    out.push_str("<main>\n<header>\n");
    out.push_str(
        "<p class=\"mark\"><span class=\"dot\" aria-hidden=\"true\"></span>G.A.L.I.O.N.</p>\n",
    );
    out.push_str("<p class=\"expand\">General Autonomous Local Intelligence Open Network</p>\n");
    out.push_str("<h1>Local status</h1>\n");
    out.push_str("<p class=\"quiet\" id=\"when\">");
    push_text(&mut out, &snap.polled_at);
    out.push_str("</p>\n<p class=\"quiet\">");
    let quiet = format!(
        "http://{}/  ·  every {} s  ·  probe budget {} ms",
        snap.bind,
        POLL_S,
        PROBE_BUDGET.as_millis()
    );
    push_text(&mut out, &quiet);
    out.push_str("</p>\n</header>\n");
    out.push_str("<p class=\"notice\" id=\"notice\"></p>\n");
    out.push_str("<div id=\"rows\">\n");
    for row in &snap.rows {
        push_card(&mut out, row);
    }
    out.push_str("</div>\n");
    out.push_str("<footer>\n<p>Reads 127.0.0.1 only. Does not start or stop a service.</p>\n<p>");
    push_text(&mut out, &snap.config_path);
    out.push_str("</p>\n</footer>\n</main>\n<script>\n");
    out.push_str(&SCRIPT.replace("POLL_MS", &(POLL_S * 1000).to_string()));
    out.push_str("\n</script>\n</body>\n</html>\n");
    out
}

pub fn page_error(bind: &str, config: &str, err: &str) -> String {
    let snap = Snapshot {
        bind: bind.to_string(),
        config_path: config.to_string(),
        polled_at: "not measured".into(),
        rows: Vec::new(),
    };
    let html = page(&snap);
    let mut line = String::from("<p class=\"notice\" id=\"notice\">");
    push_text(&mut line, err);
    line.push_str("</p>");
    html.replacen("<p class=\"notice\" id=\"notice\"></p>", &line, 1)
}

pub fn json(snap: &Snapshot) -> String {
    let mut out = String::from("{\n");
    out.push_str("  \"bind\":");
    push_json(&mut out, &snap.bind);
    out.push_str(",\n  \"polled_at\":");
    push_json(&mut out, &snap.polled_at);
    out.push_str(",\n  \"poll_s\":");
    out.push_str(&POLL_S.to_string());
    out.push_str(",\n  \"probe_budget_ms\":");
    out.push_str(&PROBE_BUDGET.as_millis().to_string());
    out.push_str(",\n  \"rows\":[\n");
    for (index, row) in snap.rows.iter().enumerate() {
        if index > 0 {
            out.push_str(",\n");
        }
        push_row_json(&mut out, row);
    }
    if !snap.rows.is_empty() {
        out.push('\n');
    }
    out.push_str("  ]\n}\n");
    out
}

pub fn json_error(err: &str) -> String {
    let mut out = String::from("{\"error\":");
    push_json(&mut out, err);
    out.push_str("}\n");
    out
}

fn push_card(out: &mut String, row: &Row) {
    out.push_str("<article class=\"card\">\n");
    out.push_str("<div class=\"top\">\n<h2>");
    push_text(out, &row.name);
    out.push_str("</h2>\n<p class=\"state ");
    out.push_str(if row.state == "up" {
        "state-up"
    } else {
        "state-down"
    });
    out.push_str("\">");
    push_text(out, row.state);
    out.push_str("</p>\n<p class=\"lat\">");
    match row.latency_ms {
        Some(ms) => {
            out.push_str(&ms.to_string());
            out.push_str(" ms");
        }
        None => out.push_str("not measured"),
    }
    out.push_str("</p>\n</div>\n<p class=\"summary\">");
    push_text(out, &row.summary);
    out.push_str("</p>\n");
    if let Some(link) = &row.link {
        if link.starts_with("http://127.0.0.1:") {
            out.push_str("<a href=\"");
            push_attr(out, link);
            out.push_str("\">");
            push_text(out, link);
            out.push_str("</a>\n");
        }
    }
    out.push_str("<p class=\"test\">");
    push_text(out, &row.test);
    out.push_str("</p>\n");
    if !row.keys.is_empty() {
        out.push_str("<dl>\n");
        for (key, value) in &row.keys {
            out.push_str("<dt>");
            push_text(out, key);
            out.push_str("</dt><dd>");
            push_text(out, value);
            out.push_str("</dd>\n");
        }
        out.push_str("</dl>\n");
    }
    if !row.more.is_empty() {
        out.push_str("<details data-id=\"");
        push_attr(out, &row.id);
        out.push_str("\"><summary>Show more</summary><pre>");
        push_text(out, &row.more);
        out.push_str("</pre></details>\n");
    }
    out.push_str("</article>\n");
}

fn push_row_json(out: &mut String, row: &Row) {
    out.push_str("    {\"id\":");
    push_json(out, &row.id);
    out.push_str(",\"name\":");
    push_json(out, &row.name);
    out.push_str(",\"kind\":");
    push_json(out, row.kind);
    out.push_str(",\"state\":");
    push_json(out, row.state);
    out.push_str(",\"latency_ms\":");
    match row.latency_ms {
        Some(ms) => out.push_str(&ms.to_string()),
        None => out.push_str("null"),
    }
    out.push_str(",\"link\":");
    match &row.link {
        Some(link) => push_json(out, link),
        None => out.push_str("null"),
    }
    out.push_str(",\"test\":");
    push_json(out, &row.test);
    out.push_str(",\"summary\":");
    push_json(out, &row.summary);
    out.push_str(",\"keys\":[");
    for (index, (key, value)) in row.keys.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str("{\"key\":");
        push_json(out, key);
        out.push_str(",\"value\":");
        push_json(out, value);
        out.push('}');
    }
    out.push_str("],\"more\":");
    push_json(out, &row.more);
    out.push('}');
}

fn push_text(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            ch => out.push(ch),
        }
    }
}

fn push_attr(out: &mut String, text: &str) {
    push_text(out, text);
}

fn push_json(out: &mut String, text: &str) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if ch.is_control() => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
}

const CSS: &str = r#"
:root {
  color-scheme: dark;
  --bg: #0a0a0c;
  --panel: #141418;
  --line: #2c2c33;
  --text: #f5f5f7;
  --muted: #a7b6c4;
  --amber: #f5a524;
  --heather: #b695cf;
}
* { box-sizing: border-box; }
html, body { margin: 0; background: var(--bg); color: var(--text); }
body {
  font: 16px/1.45 "Segoe UI", system-ui, sans-serif;
}
.skip {
  position: absolute;
  left: 12px;
  top: -40px;
  background: var(--text);
  color: var(--bg);
  padding: 8px 12px;
}
.skip:focus { top: 12px; }
main {
  width: min(720px, calc(100% - 32px));
  margin: 48px auto 64px;
}
.mark {
  display: flex;
  align-items: center;
  gap: 10px;
  margin: 0;
  letter-spacing: 0.18em;
  font-size: 13px;
}
.dot {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  background: #f5f5f7;
  display: inline-block;
}
.expand, .quiet, footer, .summary, .test {
  color: var(--muted);
}
.expand { margin: 8px 0 0; font-size: 13px; }
h1 { margin: 28px 0 8px; font-size: 32px; font-weight: 500; letter-spacing: -0.03em; }
.quiet { margin: 0; font-size: 13px; }
.notice { min-height: 1.2em; color: var(--amber); }
.card {
  background: var(--panel);
  border: 1px solid var(--line);
  border-radius: 18px;
  padding: 16px 20px;
  margin: 12px 0;
}
.top { display: flex; align-items: baseline; gap: 16px; }
h2 { margin: 0; font-size: 18px; font-weight: 500; flex: 1; }
.state { margin: 0; font-size: 13px; letter-spacing: 0.08em; text-transform: lowercase; }
.state-down { color: var(--amber); }
.lat { margin: 0; font-family: ui-monospace, "Cascadia Mono", monospace; font-size: 13px; color: var(--muted); }
.summary, .test { margin: 8px 0 0; }
a { color: var(--text); }
dl { display: grid; grid-template-columns: 8.5rem 1fr; gap: 4px 12px; margin: 12px 0 0; }
dt { color: var(--heather); font-size: 13px; }
dd { margin: 0; font-family: ui-monospace, "Cascadia Mono", monospace; font-size: 13px; }
details { margin-top: 12px; }
summary { cursor: pointer; color: var(--muted); }
pre {
  white-space: pre-wrap;
  word-break: break-word;
  font: 13px/1.45 ui-monospace, "Cascadia Mono", monospace;
  color: var(--muted);
  margin: 8px 0 0;
}
footer { margin-top: 28px; font-size: 13px; }
footer p { margin: 4px 0; }
@media (max-width: 640px) {
  main { margin-top: 28px; }
  .top { flex-wrap: wrap; }
  dl { grid-template-columns: 1fr; }
}
"#;

const SCRIPT: &str = r#"
(function () {
  var rows = document.getElementById("rows");
  var when = document.getElementById("when");
  var notice = document.getElementById("notice");
  var busy = false;
  function openIds() {
    return Array.from(rows.querySelectorAll("details[open]")).map(function (node) {
      return node.getAttribute("data-id");
    });
  }
  function restore(ids) {
    rows.querySelectorAll("details").forEach(function (node) {
      if (ids.indexOf(node.getAttribute("data-id")) !== -1) node.open = true;
    });
  }
  function tick() {
    if (busy) return;
    busy = true;
    var ids = openIds();
    fetch("/", { cache: "no-store" })
      .then(function (res) { return res.text(); })
      .then(function (text) {
        var doc = new DOMParser().parseFromString(text, "text/html");
        var next = doc.getElementById("rows");
        var nextWhen = doc.getElementById("when");
        var nextNotice = doc.getElementById("notice");
        if (!next || !nextWhen || !nextNotice) {
          notice.textContent = "The status page could not be read.";
          return;
        }
        var nodes = Array.from(next.childNodes).map(function (node) {
          return document.importNode(node, true);
        });
        rows.replaceChildren.apply(rows, nodes);
        when.textContent = nextWhen.textContent;
        notice.textContent = nextNotice.textContent;
        restore(ids);
      })
      .catch(function () {
        notice.textContent = "The status page could not be read.";
      })
      .then(function () { busy = false; });
  }
  setInterval(tick, POLL_MS);
})();
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Snapshot {
        Snapshot {
            bind: "127.0.0.1:7790".into(),
            config_path: "services.toml".into(),
            polled_at: "1970-01-01 00:00:00 UTC".into(),
            rows: vec![Row {
                id: "galion-one-live".into(),
                name: "Galion One <live>".into(),
                kind: "http".into(),
                state: "up".into(),
                latency_ms: Some(12),
                link: Some("http://127.0.0.1:7881/".into()),
                test: "Say hello.".into(),
                summary: "HTTP 200".into(),
                keys: vec![("ok".into(), "true".into())],
                more: "GET /health\n{\"ok\":true}".into(),
            }],
        }
    }

    #[test]
    fn page_escapes_and_stays_on_loopback() {
        let html = page(&sample());
        assert!(html.contains("G.A.L.I.O.N."));
        assert!(html.contains("Show more"));
        assert!(html.contains("Galion One &lt;live&gt;"));
        assert!(html.contains("http://127.0.0.1:7881/"));
        assert!(html.contains("12 ms"));
        assert!(!html.contains("0.0.0.0"));
        assert!(!html.contains("<live>"));
        let body = json(&sample());
        assert!(body.contains("\"latency_ms\":12"));
        assert!(body.contains("\"state\":\"up\""));
        assert!(!body.contains("0.0.0.0"));
    }

    #[test]
    fn a_stopped_probe_says_not_measured() {
        let mut snap = sample();
        snap.rows[0].latency_ms = None;
        let html = page(&snap);
        assert!(html.contains("not measured"));
        assert!(json(&snap).contains("\"latency_ms\":null"));
    }
}
