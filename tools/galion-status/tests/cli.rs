use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::process::Command;
use std::thread;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_galion-status"))
}

fn closed_port() -> u16 {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.local_addr().unwrap().port()
}

#[test]
fn execute_is_refused_before_a_probe() {
    let output = bin().arg("--execute").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let err = String::from_utf8(output.stderr).unwrap();
    assert!(err.contains("refuses --execute"));
}

#[test]
fn stub_listener_and_a_marker_print_the_three_states() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let open = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        if let Ok((mut sock, _)) = listener.accept() {
            let mut buf = [0_u8; 256];
            let _ = sock.read(&mut buf);
            let _ = sock.write_all(b"ok");
        }
    });
    let closed = closed_port();
    let root =
        std::env::temp_dir().join(format!("galion-status-cli-{}-{}", std::process::id(), open));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("etc/systemd/system")).unwrap();
    std::fs::write(
        root.join("etc/systemd/system/galion-welcome.service"),
        b"\n",
    )
    .unwrap();

    let mut command = bin();
    command.arg("--root").arg(&root);
    for row in galion_status::services() {
        let port = if row.name == "openmind-desktop" {
            open
        } else {
            closed
        };
        command.arg("--port").arg(format!("{}={port}", row.name));
    }
    let output = command.output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(0), "{text}{:?}", output.stderr);
    assert!(
        text.contains(&format!("{:<18} {open:>5}  up\n", "openmind-desktop")),
        "{text}"
    );
    assert!(
        text.contains(&format!("{:<18} {closed:>5}  down\n", "galion-welcome")),
        "{text}"
    );
    assert!(text.contains("voice-screen"), "{text}");
    assert!(text.contains("not installed"), "{text}");
    assert!(text.contains("This reading is this machine."));
    assert!(!text.contains("10."));
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn serve_refuses_the_live_voice_port_and_a_missing_config() {
    let live = bin().args(["serve", "--listen", "7881"]).output().unwrap();
    assert_eq!(live.status.code(), Some(2));
    assert!(live.stdout.is_empty());
    let err = String::from_utf8(live.stderr).unwrap();
    assert!(err.contains("7881"), "{err}");

    let missing = bin()
        .args([
            "serve",
            "--listen",
            "7790",
            "--config",
            "/no/such/galion-status-services.toml",
        ])
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(2));
    assert!(missing.stdout.is_empty());
    let err = String::from_utf8(missing.stderr).unwrap();
    assert!(err.contains("could not read"), "{err}");
}

#[test]
fn json_is_the_same_rows_for_scripts() {
    let closed = closed_port();
    let root = std::env::temp_dir().join(format!("galion-status-json-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let mut command = bin();
    command.arg("--json").arg("--root").arg(&root);
    for row in galion_status::services() {
        command.arg("--port").arg(format!("{}={closed}", row.name));
    }
    let output = command.output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(0), "{text}{:?}", output.stderr);
    assert!(text.starts_with("[\n"), "{text}");
    assert!(!text.contains("Galion local status"));
    for row in galion_status::services() {
        let entry = format!(
            "{{\"name\":\"{}\",\"port\":{closed},\"state\":\"not installed\"}}",
            row.name
        );
        assert!(text.contains(&entry), "{text}");
    }
    let refused = bin().args(["--execute", "--json"]).output().unwrap();
    assert_eq!(refused.status.code(), Some(2));
    assert!(refused.stdout.is_empty());
    std::fs::remove_dir_all(&root).unwrap();
}
