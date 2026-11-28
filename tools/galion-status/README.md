# Galion status

G.A.L.I.O.N. — General Autonomous Local Intelligence Open Network

One local page for the services on this machine. It reads `services.toml`, probes `127.0.0.1`, and shows up or down, the probe time, a link, and one line on what to test. HORBM rows also show the flat fields from `GET /health`. The rest sits behind Show more.

The page does not start or stop anything. It does not bind port 7881. Nothing listens until you run `serve`.

With no subcommand, the same binary still prints the architecture table in `docs/ARCHITECTURE.md` and exits. That reading is separate from this page.

## Add a row

Edit `services.toml` in this folder. The next poll reads it. A service row:

```toml
[[service]]
id = "knowledge"
name = "Knowledge"
port = 3015
path = "/"
test = "Open a card and confirm the page loads."
```

`path` is what the probe GETs. A `/health` path links the card to `http://127.0.0.1:<port>/`. Any other path links to that path. An optional `link` must start with `http://127.0.0.1:<port>/`. Set `horbm = true` to show the flat JSON fields from the health body.

A file row:

```toml
[[file]]
id = "card-generator"
name = "Card generator"
path = "G:\\galion\\knowledge-gen\\REPORT.md"
test = "Read the generator report when the file is present."
```

A Windows path and its `/mnt/<drive>/...` twin are both tried. Present is up. Absent is down.

## Run

From this folder, after a release build:

```sh
./target/release/galion-status serve
```

Open `http://127.0.0.1:7790/`. `GALION_STATUS_PORT` or `--listen` changes the port. `--config` names another toml. `GET /api/status` is the same reading as JSON.

`run-galion-status.ps1` starts that binary. It uses `target\release\galion-status.exe` when that file exists, and otherwise the WSL binary next to the script. It does not create a scheduled task.

## Windows logon task

Build the binary first. The script only starts a binary that is already there. This README does not register the task. To add one for your own user, in PowerShell:

```powershell
$Script = "G:\galion\work\tools\galion-status\run-galion-status.ps1"
$Action = New-ScheduledTaskAction -Execute "powershell.exe" -Argument "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$Script`""
$Trigger = New-ScheduledTaskTrigger -AtLogOn
Register-ScheduledTask -TaskName "GalionStatus" -Action $Action -Trigger $Trigger -Description "Local status page on 127.0.0.1:7790"
```

Change `$Script` if the repo is not at `G:\galion\work`. Remove it later with `Unregister-ScheduledTask -TaskName "GalionStatus"`. The task is not created by this repository.

## Licences

The program is MIT, the same as this repository. `tiny_http` is MIT OR Apache-2.0. Both are permissive. There are no model weights. Names and the other crate licences are in `CREDITS.md`.

## Laptop check

Run these in WSL from the repo root. Exit 0 means the command finished the way that section describes. This page does not measure itself here.

```sh
cd /mnt/g/galion/work
cargo build --manifest-path tools/galion-status/Cargo.toml --locked --release
cargo test --manifest-path tools/galion-status/Cargo.toml --locked
./tools/galion-status/target/release/galion-status --json
./tools/galion-status/target/release/galion-status serve
```

`cargo build` exits 0 when the release binary is written. `cargo test` exits 0 when every test passes. `--json` exits 0 after it prints the architecture rows. It dials `127.0.0.1` and does not listen. `serve` keeps running and listens on `127.0.0.1:7790`. Open that page, then `http://127.0.0.1:7790/api/status`. Stop it with Ctrl-C. The shell's interrupt code is 130. A bad flag, a missing config, or a request to bind 7881 exits 2 before anything listens. If the chosen port is already taken, `serve` exits 1.
