//! The status page. It listens only when `serve` is asked for, and only on `127.0.0.1`.
//!
//! Port 7881 is refused so this process cannot take the live Galion One socket.

use std::env;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::process::ExitCode;

use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

use crate::render::{json, json_error, page, page_error};
use crate::snapshot::{self, PROBE_BUDGET};

const DEFAULT_PORT: u16 = 7790;
const LIVE_VOICE_PORT: u16 = 7881;

struct Opts {
    port: u16,
    config: PathBuf,
}

pub fn run(args: &[String]) -> ExitCode {
    let opts = match parse_args(args) {
        Ok(Some(opts)) => opts,
        Ok(None) => return ExitCode::from(0),
        Err(err) => {
            eprintln!("galion-status: {err}");
            return ExitCode::from(2);
        }
    };
    if let Err(err) = crate::config::load(&opts.config) {
        eprintln!("galion-status: {err}");
        return ExitCode::from(2);
    }
    let bind_to = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), opts.port);
    let server = match Server::http(bind_to) {
        Ok(server) => server,
        Err(err) => {
            eprintln!(
                "galion-status: could not bind {}: {err}",
                listen_label(opts.port)
            );
            return ExitCode::from(1);
        }
    };
    let bound = server.server_addr();
    let Some(addr) = bound.clone().to_ip() else {
        eprintln!("galion-status: refused a bind that is not 127.0.0.1");
        return ExitCode::from(1);
    };
    if !is_loopback(addr) {
        eprintln!("galion-status: refused a bind that is not 127.0.0.1");
        return ExitCode::from(1);
    }
    eprintln!("galion-status listening on http://{bound}/");
    let label = addr.to_string();
    for request in server.incoming_requests() {
        handle(request, &opts, &label);
    }
    ExitCode::from(0)
}

fn handle(mut request: Request, opts: &Opts, bind: &str) {
    let is_get = request.method() == &Method::Get;
    let url = request.url().to_string();
    let _ = std::io::copy(request.as_reader(), &mut std::io::sink());
    if !is_get {
        respond(request, 405, "text/plain; charset=utf-8", "GET only\n");
        return;
    }
    let path = url.split('?').next().unwrap_or(url.as_str());
    let config_label = opts.config.display().to_string();
    match path {
        "/" => match snapshot::take(&opts.config, bind, PROBE_BUDGET) {
            Ok(snap) => respond(request, 200, "text/html; charset=utf-8", page(&snap)),
            Err(err) => respond(
                request,
                500,
                "text/html; charset=utf-8",
                page_error(bind, &config_label, &err),
            ),
        },
        "/api/status" => match snapshot::take(&opts.config, bind, PROBE_BUDGET) {
            Ok(snap) => respond(request, 200, "application/json; charset=utf-8", json(&snap)),
            Err(err) => respond(
                request,
                500,
                "application/json; charset=utf-8",
                json_error(&err),
            ),
        },
        _ => respond(request, 404, "text/plain; charset=utf-8", "not found\n"),
    }
}

fn respond(request: Request, code: u16, content_type: &str, body: impl AsRef<str>) {
    let headers = [
        header("Content-Type", content_type),
        header("Cache-Control", "no-store"),
        header("X-Content-Type-Options", "nosniff"),
    ];
    let mut response =
        Response::from_string(body.as_ref().to_string()).with_status_code(StatusCode(code));
    for item in headers {
        response = response.with_header(item);
    }
    let _ = request.respond(response);
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes())
        .unwrap_or_else(|_| Header::from_bytes(b"X-Galion", b"status").unwrap())
}

/// `None` means help was printed.
fn parse_args(args: &[String]) -> Result<Option<Opts>, String> {
    let mut listen = None;
    let mut config = None;
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if arg == "serve" || arg == "--serve" {
            index += 1;
            continue;
        }
        if arg == "--help" || arg == "-h" {
            print_help();
            return Ok(None);
        }
        if arg == "--listen" {
            let Some(value) = args.get(index + 1) else {
                return Err("--listen needs a port".into());
            };
            listen = Some(parse_port(value)?);
            index += 2;
            continue;
        }
        if arg == "--config" {
            let Some(value) = args.get(index + 1) else {
                return Err("--config needs a file".into());
            };
            config = Some(PathBuf::from(value));
            index += 2;
            continue;
        }
        return Err(format!("unknown argument {arg}"));
    }
    let port = match listen {
        Some(port) => check_port(port)?,
        None => port_from_env()?,
    };
    let config = match config {
        Some(path) => path,
        None => default_config()?,
    };
    Ok(Some(Opts { port, config }))
}

fn print_help() {
    println!("galion-status serve [--listen PORT] [--config FILE]");
    println!("Serves the local status page on 127.0.0.1. Default port is 7790.");
    println!("GALION_STATUS_PORT sets the port when --listen is absent.");
    println!("GALION_STATUS_CONFIG names services.toml when --config is absent.");
    println!("The page is not started unless serve is present. It does not bind 7881.");
}

fn port_from_env() -> Result<u16, String> {
    match env::var("GALION_STATUS_PORT") {
        Err(_) => Ok(DEFAULT_PORT),
        Ok(value) if value.trim().is_empty() => Ok(DEFAULT_PORT),
        Ok(value) => check_port(parse_port(value.trim())?),
    }
}

fn parse_port(value: &str) -> Result<u16, String> {
    value
        .parse::<u16>()
        .map_err(|_| format!("{value} is not a port"))
}

fn check_port(port: u16) -> Result<u16, String> {
    if port == 0 {
        return Err("port 0 is not used".into());
    }
    if port == LIVE_VOICE_PORT {
        return Err("refuses to bind 7881".into());
    }
    Ok(port)
}

pub fn listen_label(port: u16) -> String {
    format!("127.0.0.1:{port}")
}

fn is_loopback(addr: SocketAddr) -> bool {
    addr.ip() == IpAddr::V4(Ipv4Addr::LOCALHOST)
}

fn default_config() -> Result<PathBuf, String> {
    if let Some(path) = env::var_os("GALION_STATUS_CONFIG") {
        return Ok(PathBuf::from(path));
    }
    let cwd = PathBuf::from("services.toml");
    if cwd.is_file() {
        return Ok(cwd);
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            let beside = dir.join("services.toml");
            if beside.is_file() {
                return Ok(beside);
            }
        }
    }
    Err("services.toml not found. Pass --config, or run from tools/galion-status.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_listen_label_is_loopback_and_the_live_port_is_refused() {
        assert_eq!(listen_label(7790), "127.0.0.1:7790");
        assert!(check_port(7881).unwrap_err().contains("7881"));
        assert!(check_port(0).is_err());
        assert_eq!(check_port(7790).unwrap(), 7790);
        assert!(is_loopback(SocketAddr::new(
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            7790
        )));
        assert!(!is_loopback(SocketAddr::new(
            IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            7790
        )));
    }
}
