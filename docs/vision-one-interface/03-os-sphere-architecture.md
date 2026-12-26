# OS sphere architecture

*Galion Studio · 26 December 2026 (Europe/Zagreb, CET, UTC+1).*

This page is the architecture audit for one operating-system sphere. It sits in `docs/vision-one-interface/` beside [the one-interface manifesto](01-one-interface-manifesto.md) and [the universe discovery horizon](02-universe-discovery-horizon.md). Status words follow [Branding V2](../brand/BRANDING-V2.md): **in development** means underway and unfinished; **roadmap** means a later profile or image; **planned** means a price or a host that is written down and is not on sale. A goal is a direction. A goal is not a ship date.

G.A.L.I.O.N. means General Autonomous Local Intelligence Open Network. Galion is the ecosystem. Galion Studio is the maker. The owner is Maciej Grajczyk. Galion Labs is the open community and the name on the copyright and licence lines. The licence is MIT, also written Perpetual Open MIT. Galion OS is free forever.

The master slogan, used whole: "The seamless connection with the human being, on the voice only."

A claim on this page is a **lock**, a **record**, or a **horizon**, in the sense of [GALION-FOREVER-REFERENCE.md](../GALION-FOREVER-REFERENCE.md). This page reports no new measurement. A number that was not measured is **not measured**.

## Point zero

The work starts from rules that already govern this studio. If a piece is not needed, it should not exist. First make it work, then make it beautiful. The CPU owns the loop. The person's machine holds the work. Laptop files stay under `G:\galion`. The real gate machine is `GALION-STUDIO`. A claim names its source. When Galion does not know, it says `"I don't know."` Open work is reused under MIT, Apache-2.0, BSD, or MPL, and credited. What Galion builds stays MIT, free, and open.

This audit reads `main` of `galion-studio/galion-operating-system` on 26 December 2026, after pull requests 98 through 104. It lists real paths in this tree. It does not invent a path. Sibling repositories are named only where a file in this tree already names them.

## 1. Founder vision, 26 December 2026

Maciej Grajczyk recorded the sphere in a founder voice memo. The verbatim span is stored in [GALION-FOREVER-REFERENCE.md](../GALION-FOREVER-REFERENCE.md) and in [`surfaces/vision-archive/manifest.example.json`](../../surfaces/vision-archive/manifest.example.json). The example manifest records speaker Maciej Grajczyk, recorded at `2026-12-26T19:34:00+01:00`, duration `106.1` seconds. Private audio stays on the laptop. It is not in git.

The memo, as locked:

> "So imagine all of the operational systems like Windows, Linux, Macs or I don't have them like Android or Smart TVs, everything belongs in one sphere of operating system, okay? And there are just too much buttons everywhere. And if you provide a user just one interface that he can connect through and it's your interface on their phones, smart TVs, their smart watches, is very intelligent infrastructure that can adapt in real time. Inside of it is a core, core with agentic powers, okay? So there is a lot, there is primary one agent, one model, one brain that thinks. And that is your companion, okay? Because we can see currently I have predicted this a long time ago, but we are going into the bot era, okay? So everybody is trying to do its own companions. And we have created a base on the old Microsoft technology from 2012, from the, you know, clever bot era, very CPU efficient engine for like compiler and decompiler for retrieving the raw data, okay? And that is, it's a bit different than AI, but it has all of the characteristics of the AI."

Read that memo as the shape of this audit:

- One sphere. Windows, Linux, macOS, Android, Smart TV, and watch sit inside one operating-system idea.
- Too many buttons. Each host OS asks the person to learn a different maze.
- One adaptive interface. The person meets Galion on the phone, the Smart TV, the watch, and the laptop.
- One companion brain. Inside the surface is one primary agent, one model, one brain that thinks.
- One retrieval engine. The CPU compiler and decompiler retrieve raw data. It is a different machine from a generative model.

The 26 December lock for the first screen is a zero-install local Web/PWA `--u` surface. It binds `127.0.0.1` and the LAN. The same surface adapts across desktop, phone, TV, and watch. A custom kernel install is a later image. It is not day one.

The 2012 Microsoft / Cleverbot-era line is the founder's spoken origin for the retrieval engine. [01-one-interface-manifesto.md](01-one-interface-manifesto.md) records publisher dates that do not support 2012 as the launch year of Cleverbot or XiaoIce. This page keeps the memo and that correction. It does not add a second history.

## 2. Inventory: what already exists

Every path below is on `main` of this repository. A status word is the status of that piece, not a claim that the sphere is finished.

### 2a. Vision, brand, and company notes

| Path | What it is | Sphere map |
|---|---|---|
| [`docs/GALION-FOREVER-REFERENCE.md`](../GALION-FOREVER-REFERENCE.md) | Point Zero. Founder locks of 26 December 2026. | Index. Start here. |
| [`docs/vision-one-interface/01-one-interface-manifesto.md`](01-one-interface-manifesto.md) | Three layers: `--u` surface, companion core, HORBM. | Architecture manifesto. Written before the `--u` preview landed. Still says `--u` is a design name. |
| [`docs/vision-one-interface/02-universe-discovery-horizon.md`](02-universe-discovery-horizon.md) | Discovery horizon on the same honesty rule. | Long use of the surface, after the companion can tell a fact from a hole. |
| [`docs/brand/BRANDING-V2.md`](../brand/BRANDING-V2.md) | Names, status words, colour, one-dot surface. | Tokens the surfaces already copy: ground `#0A0A0C`, amber `#F5A524`, violet `#7C3AED`, dot `#F5F5F7`. |
| [`docs/brand/marks/`](../brand/marks/) | Canonical Galion marks. | Identity. Not a second interface. |
| [`docs/brand/archive/`](../brand/archive/) | Historical marks, including Cargen and Forge copies. | Archive. Frozen as history. |
| [`docs/company/THE-WORLD.md`](../company/THE-WORLD.md) | Meaning: we are all one. One presence. | Companion stance. |
| [`docs/company/WHAT-IS-GALION.md`](../company/WHAT-IS-GALION.md) | What a person can use today. | Honesty bound. No published OS image. |
| [`docs/company/DEVELOPMENT-PLAN.md`](../company/DEVELOPMENT-PLAN.md) | Nine-step voice path after 28 November 2026. | Companion gate. Voice stays behind that path. |
| [`docs/company/INVESTOR-QA.md`](../company/INVESTOR-QA.md), [`POLITICIAN-QA.md`](../company/POLITICIAN-QA.md) | Hard questions the trees can answer. | Public claims stay inside these files. |
| [`docs/company/reviews/2026-11-28/`](../company/reviews/2026-11-28/) | Owner rules and the live voice test. | Record. The conversation did not pass. |

### 2b. Newly merged surfaces

These four folders are the 26 December surface work. None of them imports another. Each preview is its own page.

| Path | Files on disk | What it does today | Sphere map | Status |
|---|---|---|---|---|
| [`surfaces/adaptive-shell/`](../../surfaces/adaptive-shell/) | `README.md`, `index.html`, `shell.css`, `shell.js` | One window, one prompt, one `--u` unit. Forms `desk`, `hand`, `room`, `glance`. Opens from the file or from `127.0.0.1`. Replies are labelled demo state. Does not call Hermes. | Layer (a): the adaptive glass. `--u` is implemented here. | In development. Offline preview. |
| [`surfaces/layout-engine/`](../../surfaces/layout-engine/) | `README.md`, `demo.html`, `layout-engine.js`, `states.css` | Deterministic modes `ambient`, `chat`, `card`, `action`. Same payload, same mode. A miss in chat is `I don't know.` Demo data is labelled. | Layer (a): how the one surface morphs. Not a second product. | In development. Demo host. |
| [`surfaces/input-adapters/`](../../surfaces/input-adapters/) | `README.md`, `demo.html`, `focus-ring.css`, `input-adapter.js` | Desktop, TV, watch, and touch become six intents: `focus-command`, `submit`, `back`, `next-card`, `prev-card`, `toggle-details`. Marked in development. | Layer (a): one intent set across the sphere's input styles. | In development. Local preview. |
| [`surfaces/vision-archive/`](../../surfaces/vision-archive/) | `README.md`, `index.html`, `archive.css`, `archive.js`, `manifest.example.json`, `transcribe-local.sh`, `.gitignore` | Offline founder-memo archive. Search, play local audio, CPU transcript helper. Example manifest holds the 26 December vision span. | Founder record for the sphere. Not the companion surface. | In development. Local archive. |

`--u` in [`surfaces/adaptive-shell/shell.js`](../../surfaces/adaptive-shell/shell.js) is one percent of the short side, then clamped. Form comes from viewport metrics plus pointer and hover media. There is no per-device stylesheet pack.

The forever reference snapshot lists three companion previews. `surfaces/vision-archive/` landed after that snapshot, in pull request 104. This inventory includes it.

### 2c. Operating-system direction already in this tree

| Path | What it is | Sphere map | Status |
|---|---|---|---|
| [`README.md`](../../README.md) | Public OS page. One window, one gradient, one prompt field. Profiles: Galion OS Voice, then Hermes GUI. | Long OS direction. Does not yet name `surfaces/`. | Record. |
| [`LICENSE`](../../LICENSE), [`NOTICE`](../../NOTICE) | MIT. Copyright Galion Labs. | Open-by-default lock. | Record. |
| [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md) | Four-piece map: Galion OS, Galion Research, Open Mind, Galion Voice. Loopback ports. | Host-machine map. Predates `surfaces/`. | Record. |
| [`docs/STACK-MAP.md`](../STACK-MAP.md) | Commit-cited piece map, read 21 November 2026. | Same. Predates `surfaces/`. | Record. Snapshot. |
| [`docs/deep-dive/`](../deep-dive/) | Phase 2 reading, including [`horbm.md`](../deep-dive/horbm.md). | HORBM and the voice seam. | Record. Snapshot. |
| [`docs/voice-profile/`](../voice-profile/) | Voice-first and Hermes GUI notes. [`FB0-SURFACE.md`](../voice-profile/FB0-SURFACE.md) is the one-dot framebuffer spec. | Later image classes of the same companion. | Roadmap. Spec, not a built image. |
| [`galion-init/`](../../galion-init/) | In-memory boot plan. Refuses to be PID 1. `galion-welcome` binds loopback port 18711. | Later Galion OS image. Day one does not wait on it. | In development. Prototype. |
| [`packaging/`](../../packaging/) | Dry-run image skeleton. Pi 5 seed tarball. Windows WSL and one-click start. | Host install paths. Not a custom kernel. | In development. |
| [`packaging/windows/wsl-on-g/`](../../packaging/windows/wsl-on-g/) | Imports `Galion-Ubuntu` onto `G:\galion`. | Windows laptop path. Host OS stays Windows. | Record. Installer exists. |
| [`packaging/windows/one-click/`](../../packaging/windows/one-click/) | Starts the local loopback stack. Binds `127.0.0.1`. | Laptop start. | Record. |
| [`docs/PI5.md`](../PI5.md), [`PI5-SEED.md`](../PI5-SEED.md), [`PI5-SEED-BOOT.md`](../PI5-SEED-BOOT.md), [`PI5-SYMPHONY.md`](../PI5-SYMPHONY.md), [`PI5-FIRST-REAL-BOOT.md`](../PI5-FIRST-REAL-BOOT.md) | Raspberry Pi OS stays the OS. Seeds are tarballs. No Pi 5 board run is recorded. | Board path inside the sphere, still on a host OS. | In development. Board result **not measured**. |
| [`docs/PACKAGING.md`](../PACKAGING.md), [`PACKAGING-DECISIONS.md`](../PACKAGING-DECISIONS.md) | Ubuntu 26.04 image plan. Waits on `galion-init`. | Later image. | Roadmap. |
| [`desktop/`](../../desktop/) | Session look, tokens, greeter, boot art. | Later Hermes GUI image chrome. | In development. Image not published. |
| [`site/`](../../site/) | Static landing pages. Local only. Not deployed. | Editorial pages. Not the companion. | Record. |
| [`functions/api/region.js`](../../functions/api/region.js), [`scripts/serve_site.py`](../../scripts/serve_site.py) | Local site preview. `serve_site.py` refuses any host other than `127.0.0.1`. | Loopback habit. | Record. |
| [`tools/galion-status/`](../../tools/galion-status/) | Rust status page. `serve` listens on `127.0.0.1:7790`. Credits `tiny_http`. | Local ops glass. Not the companion. | Record. |
| [`labs/`](../../labs/) | Galion Labs kit. Organisation is a manual owner step. | Open community. | Record. |
| [`docs/swarm-8/`](../swarm-8/), [`docs/swarm-9/`](../swarm-9/) | 15 November 2026 swarm notes. | History. | Archive. |

### 2d. Sibling trees this repository already names

These are not files in this tree. They are the rest of the sphere as this repository already records them.

| Tree | Role in the sphere | Record in this repo |
|---|---|---|
| `galion-studio/galion-knowledge` | Cards, truth gate, `horbm-memory`. Release `v2.0.0`. | Forever reference, point 1. |
| `galion-studio/galion-one-voice` | Galion One, Galion Voice, 80 ms clock. | Architecture, forever reference. Voice frozen until the text companion is rock-solid. |
| `galion-studio/obsidian-open-mind` | Desktop layer. Loopback console. | Architecture. Obsidian frozen under the same 30-day lock. |
| `galion-studio/hermes-research` | Research desk. Loopback. | Architecture. Side path for a hard question. |

### 2e. What the lock still lacks on this tree

The forever reference says a LAN bind, a PWA install path, and a live companion reply are the rest of the first-screen lock. On `main` today:

- No surface file contains a web app manifest or a service worker.
- Adaptive-shell, input-adapters, and vision-archive preview commands bind `127.0.0.1`. None of those notes bind the LAN.
- [`surfaces/layout-engine/README.md`](../../surfaces/layout-engine/README.md) starts `python3 -m http.server 4173` with no `--bind`. Python documents that `http.server` binds all interfaces by default ([http.server](https://docs.python.org/3/library/http.server.html)). That preview command is wider than the loopback rule.
- Adaptive-shell replies are demo state. Layout-engine demo replies are labelled. Neither page calls HORBM or Knowledge `v2.0.0`.
- The three companion pieces are not one page.

A live HORBM text companion window on `GALION-STUDIO` remains the 30-day deliverable. It is done when that laptop shows it.

## 3. Architecture: zero-install Web/PWA `--u` bridge

Day one keeps the host OS. Windows, Linux, macOS, Android, a Smart TV browser, and a watch browser open one local page. Galion does not ask for a custom kernel, a store listing, or a second personality.

```text
  Windows   Linux   macOS   Android   Smart TV   Watch
     |        |       |        |          |         |
     +--------+-------+--------+----------+---------+
                          |
                          v
              host browser  /  later PWA shell
                          |
          +---------------+----------------+
          |  127.0.0.1   |   LAN (lock)    |
          |  default     |   not on disk   |
          +---------------+----------------+
                          |
                          v
              one --u surface
              forms: desk | hand | room | glance
                          |
          +---------------+----------------+
          | layout modes                   |
          | ambient | chat | card | action |
          | input intents                  |
          | desktop | TV | watch | touch   |
          +---------------+----------------+
                          |
                          v
              one companion core
              Galion  ·  Samantha / Jarvis
                          |
                          v
              HORBM  ·  CPU  ·  Knowledge cards
              hit with source  |  "I don't know."
                          |
          +---------------+----------------+
          | Hermes / Research   side path  |
          | Voice 80 ms clock   frozen now |
          | galion-init image   later      |
          +--------------------------------+
```

```mermaid
flowchart TB
  subgraph hosts["Host OS sphere — keep the kernel on day one"]
    W[Windows]
    L[Linux]
    M[macOS]
    A[Android]
    T[Smart TV]
    H[Watch]
  end

  hosts --> B["Host browser / later PWA"]
  B --> Bind["Bind: 127.0.0.1 default, LAN by lock"]
  Bind --> U["One --u surface"]
  U --> Forms["desk / hand / room / glance"]
  Forms --> Modes["ambient / chat / card / action"]
  Forms --> Intents["desktop / TV / watch / touch intents"]
  Modes --> Core["One companion core"]
  Intents --> Core
  Core --> HORBM["HORBM on the CPU"]
  HORBM --> Cards["Knowledge cards"]
  HORBM --> Miss["I don't know."]
  Core -.-> Research["Galion Research side path"]
  Core -.-> Voice["Voice clock — frozen until text companion"]
  Image["galion-init image — later"] -.-> U
```

How the pieces already on disk sit in that drawing:

1. **Host OS stays.** [`packaging/windows/wsl-on-g/README.md`](../../packaging/windows/wsl-on-g/README.md) keeps Windows and adds Ubuntu under WSL on `G:\galion`. [`docs/PI5.md`](../PI5.md) keeps Raspberry Pi OS and copies seeds. The same rule covers macOS, Android, TV, and watch: the browser is the first Galion install.
2. **`--u` adapts the glass.** [`surfaces/adaptive-shell/`](../../surfaces/adaptive-shell/) already chooses `desk`, `hand`, `room`, and `glance` from the viewport. That is the sphere's screen classes without a second product.
3. **Layout and input stay inside the one surface.** [`surfaces/layout-engine/`](../../surfaces/layout-engine/) morphs modes. [`surfaces/input-adapters/`](../../surfaces/input-adapters/) turns remote, crown, swipe, and keys into the same intents. Demo pages are previews. They are not extra companions.
4. **The companion is one brain.** The memo asks for one primary agent. HORBM retrieves cards. A miss is `"I don't know."` Hermes stays the research side path. The 80 ms voice clock stays off that path.
5. **The image comes later.** [`galion-init/`](../../galion-init/) refuses PID 1. Galion OS Voice and the Hermes GUI remain image profiles. They reuse the same companion. They do not block the local page.

Bind rule, kept exact:

- Default listen address is `127.0.0.1`.
- The 26 December surface lock adds LAN so a phone, a TV, or a watch on the same network can open the page.
- A public address is a new decision. This page does not make it.
- Nothing listens until a person starts it.

PWA, kept exact: a later install path may add a manifest and a service worker so the same page can sit on a home screen. That path is not on disk. Until it is, the honest name is local Web preview.

## 4. Kill and freeze

First principles: if it is not needed, it should not exist. Kill means stop spending the core on it. Freeze means leave the files, and do not grow them, until the named gate is true.

### Kill now

| Item | Why it is extra |
|---|---|
| A fourth companion shell | Three companion previews already exist and do not compose. A new shell adds buttons. |
| Per-device native apps as the first ship | The lock is one Web/`--u` surface. Native Android, watchOS, Tizen, or a TV SDK would multiply mazes. |
| A custom kernel or PID 1 as the day-one gate | `galion-init` refuses PID 1. The host OS already boots. |
| Demo replies presented as Galion | Adaptive-shell and layout-engine label demo state. Calling that a live companion is a lie. |
| Wikipedia, or any encyclopedia scrape, as a card source | Forever reference and knowledge credits reject it. |
| A cloud brain or paid API on the ordinary companion turn | CPU-first lock. Escalation, if it comes, is a named consented step. |
| Public bind, tunnel, or hosted companion | Loopback is the default. LAN is the only added bind in the lock. |
| A second knowledge store or a second personality per device | One sphere, one companion, one card store. |

### Freeze until the 30-day text companion is rock-solid

The forever reference freezes Voice, Obsidian, DMF, and Coin until one working HORBM text companion window on `GALION-STUDIO` is backed by the adaptive surface and Knowledge V2 cards.

| Item | Keep on disk | Do not grow until |
|---|---|---|
| Voice path in `galion-one-voice` | Yes. Record stays. | Text companion window shows a sourced hit or `"I don't know."` |
| Obsidian Open Mind desktop growth | Yes. | Same gate. |
| DMF, Coin | Named in the lock. Descriptions were not found in this tree when Point Zero was written. | Same gate. |
| Galion OS image, `galion-init` as PID 1, Plymouth, GDM session | Yes, as prototype and notes. | Companion core is honest on the laptop. |
| Pi 5 board bring-up beyond the written seed notes | Yes. | Same. A board result is still **not measured**. |
| PWA install polish, Workbox, store wrappers | Not on disk. | One composed `--u` page answers from cards. |
| New brand-archive copies, new landing-page hosts | Archive and `site/` stay. | Editorial work waits. This repository does not deploy `site/`. |
| Plus / Ultra checkout | Prices stay labelled planned. `paid_tiers` stays false. | Owner lock, with counsel. |

### Keep, and compose

Keep [`surfaces/adaptive-shell/`](../../surfaces/adaptive-shell/), [`surfaces/layout-engine/`](../../surfaces/layout-engine/), and [`surfaces/input-adapters/`](../../surfaces/input-adapters/). Compose them into one page. Keep [`surfaces/vision-archive/`](../../surfaces/vision-archive/) as the founder record. Keep [`tools/galion-status/`](../../tools/galion-status/) as the loopback ops page. Keep Knowledge `v2.0.0` as the card source.

Stale sentences, left unedited by this audit: the manifesto still says `--u` is a design name; the forever reference still omits `surfaces/vision-archive/`; the root README, `docs/ARCHITECTURE.md`, and `docs/STACK-MAP.md` still omit `surfaces/`. Later notes can correct those files. This page does not.

## 5. Recommendations

Each choice names the pick, why it was chosen, and the rejected alternatives. Licences below were read from the project's own licence page on 26 December 2026. A rejected project is credited. It is not vendored by this audit.

### 5.1 Day-one host

**Pick.** Keep the person's current OS. Serve one local page.

**Why.** The memo puts every OS inside one sphere. The first-screen lock is zero-install Web/PWA. Windows already has [`packaging/windows/wsl-on-g/`](../../packaging/windows/wsl-on-g/). The Pi already keeps Raspberry Pi OS. A kernel install on day one would block the phone, the TV, and the watch.

**Rejected.**

- Custom Galion kernel on day one. Later image work stays in [`galion-init/`](../../galion-init/) and [`docs/PACKAGING.md`](../PACKAGING.md).
- [Electron](https://github.com/electron/electron) — MIT, Electron contributors and GitHub Inc. A desktop install. It does not open on a stock TV or watch browser, and it is not zero-install.
- [Tauri](https://github.com/tauri-apps/tauri) — MIT or Apache-2.0, The Tauri Programme in the Commons Conservancy. Smaller native shell. Still an install. Same day-one miss.

### 5.2 Surface stack

**Pick.** Vanilla HTML, CSS, and JavaScript. One `--u` unit. Brand tokens from Branding V2. No framework. No CDN.

**Why.** The three companion previews already keep that rule. A TV browser and a watch browser can load a static page. Extra runtime is a second product.

**Rejected.**

- [React](https://github.com/facebook/react) — MIT, Meta Platforms, Inc. and affiliates. Capable. Not needed for one prompt, four modes, and six intents.
- Per-device stylesheets or native UI kits. `--u` already chooses form from the viewport.

### 5.3 Bind and serve

**Pick.** Default `127.0.0.1`. Add LAN only for the adaptive screen, as the 26 December lock writes. Preview with Python `http.server` and an explicit `--bind 127.0.0.1`. When a Rust host is needed, follow [`tools/galion-status/`](../../tools/galion-status/), which already serves loopback with `tiny_http`.

**Why.** Loopback is the standing rule. LAN is the sphere's way for a phone or TV to reach the laptop brain. `tiny_http` is already credited in [`tools/galion-status/CREDITS.md`](../../tools/galion-status/CREDITS.md).

**Rejected.**

- Bind all interfaces by default. [`surfaces/layout-engine/README.md`](../../surfaces/layout-engine/README.md) currently omits `--bind`. That is a preview gap, not a new policy.
- Public host, tunnel, or cloud relay.
- [axum](https://github.com/tokio-rs/axum) — MIT, axum Contributors. Fine later. Heavier than static files plus the loopback server this tree already has.
- Python [`http.server`](https://docs.python.org/3/library/http.server.html) — PSF License Version 2, Python Software Foundation. Keep it for preview. The docs say it is not recommended for production, and it binds all interfaces unless `--bind` is set.

**Credit, already in this tree.** [tiny_http](https://github.com/tiny-http/tiny-http) — MIT OR Apache-2.0, tiny-http contributors. Used by `galion-status`. Not yet used by `surfaces/`.

### 5.4 PWA

**Pick.** After one composed page works, add a small manifest and a first-party service worker. No extra library until that pair is not enough.

**Why.** The lock names PWA. Nothing on disk implements it. Workbox is the usual helper. It is not needed to cache four static files.

**Rejected for now.**

- [Workbox](https://github.com/GoogleChrome/workbox) — MIT, Google LLC. Credit if a later cache needs it. Do not add it to prove a preview.
- App-store wrappers as the first TV or watch path.

### 5.5 Companion core

**Pick.** One primary agent. HORBM on the CPU. Knowledge cards with source, date, and speaker. Miss: `"I don't know."` Optional local or API escalation only as a named, consented heavy step, off the ordinary turn.

**Why.** The memo asks for one brain. The 28 November 2026 test showed a card reader that still spoke a wrong card. Fluency is the failure mode. Retrieval can refuse.

**Rejected.**

- A generative model as the ordinary companion.
- A different personality or brain per device.
- Hermes on the 80 ms voice tick. Architecture already keeps Hermes on the side band.

### 5.6 Compose the three companion previews

**Pick.** One host page that loads `--u` from adaptive-shell, modes from layout-engine, and intents from input-adapters. Demo chrome stays outside the companion, as the layout-engine README already says.

**Why.** Three pages are three interfaces. The memo asks for one.

**Rejected.** Shipping the three demos as three products. Adding on-screen mode buttons to the companion surface.

### 5.7 Founder archive transcription

**Pick.** Keep [`surfaces/vision-archive/transcribe-local.sh`](../../surfaces/vision-archive/transcribe-local.sh): CPU, local files, no invented text.

**Why.** The helper already records the credits. Private audio stays off git.

**Credit, already named by that folder.**

- [faster-whisper](https://github.com/SYSTRAN/faster-whisper) — MIT, SYSTRAN. CPU int8 transcription.
- [CTranslate2](https://github.com/OpenNMT/CTranslate2) — MIT, SYSTRAN and the OpenNMT authors.
- [OpenAI Whisper](https://github.com/openai/whisper) — MIT, OpenAI. Model family.
- [whisper.cpp](https://github.com/ggml-org/whisper.cpp) — MIT, the ggml authors. Same family. The helper uses faster-whisper.

**Rejected.** A cloud speech API. Committing `.m4a` or `.wav`.

### 5.8 Later image

**Pick.** Galion OS Voice first, then Hermes GUI, both on Linux and Rust, after the text companion is honest. Until then, seeds sit on a host OS.

**Why.** README and the voice-profile notes already write that order. The sphere does not need the image to put one page on a TV.

**Rejected.** Drawing a watch face or a TV OS before HORBM can answer ordinary talk. That repeats the 28 November mistake: a surface, and nothing honest to say.

## What stays true

- If it is not needed, it should not exist.
- First make it work, then make it beautiful.
- Rust, CPU, local-first. Laptop files under `G:\galion`. Gate machine `GALION-STUDIO`.
- Real data only. No fabricated benchmarks. Unmeasured stays **not measured**.
- Reuse open building blocks. Credit them.
- MIT, free, and open. The licence file is not edited from this folder.
- `"I don't know."` is a complete answer.
- The 28 November 2026 voice test is part of the record. The conversation did not pass.
- Day one is one local page on the OS the person already has.

This folder adds vision notes only. It does not change `galion-init`, the surfaces, the voice locks, the knowledge cards, or the licence.

## Sources

Repository files this page relies on:

- [`README.md`](../../README.md), [`LICENSE`](../../LICENSE), [`NOTICE`](../../NOTICE)
- [`docs/GALION-FOREVER-REFERENCE.md`](../GALION-FOREVER-REFERENCE.md)
- [`docs/vision-one-interface/01-one-interface-manifesto.md`](01-one-interface-manifesto.md), [`02-universe-discovery-horizon.md`](02-universe-discovery-horizon.md)
- [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md), [`docs/STACK-MAP.md`](../STACK-MAP.md)
- [`docs/brand/BRANDING-V2.md`](../brand/BRANDING-V2.md)
- [`docs/company/WHAT-IS-GALION.md`](../company/WHAT-IS-GALION.md), [`THE-WORLD.md`](../company/THE-WORLD.md), [`DEVELOPMENT-PLAN.md`](../company/DEVELOPMENT-PLAN.md)
- [`docs/deep-dive/horbm.md`](../deep-dive/horbm.md)
- [`docs/voice-profile/README.md`](../voice-profile/README.md), [`FB0-SURFACE.md`](../voice-profile/FB0-SURFACE.md)
- [`docs/PI5.md`](../PI5.md), [`docs/PACKAGING.md`](../PACKAGING.md)
- [`surfaces/adaptive-shell/README.md`](../../surfaces/adaptive-shell/README.md), [`shell.js`](../../surfaces/adaptive-shell/shell.js)
- [`surfaces/layout-engine/README.md`](../../surfaces/layout-engine/README.md)
- [`surfaces/input-adapters/README.md`](../../surfaces/input-adapters/README.md)
- [`surfaces/vision-archive/README.md`](../../surfaces/vision-archive/README.md), [`manifest.example.json`](../../surfaces/vision-archive/manifest.example.json)
- [`galion-init/README.md`](../../galion-init/README.md)
- [`packaging/windows/wsl-on-g/README.md`](../../packaging/windows/wsl-on-g/README.md), [`packaging/windows/one-click/README.md`](../../packaging/windows/one-click/README.md)
- [`tools/galion-status/README.md`](../../tools/galion-status/README.md), [`CREDITS.md`](../../tools/galion-status/CREDITS.md)
- [`scripts/serve_site.py`](../../scripts/serve_site.py)
- [`site/README.md`](../../site/README.md), [`labs/README.md`](../../labs/README.md)

Public licence and documentation pages, read 26 December 2026:

- [Electron LICENSE](https://github.com/electron/electron/blob/main/LICENSE) — MIT
- [Tauri architecture, licence](https://v2.tauri.app/concept/architecture/) — MIT or Apache-2.0
- [React LICENSE](https://github.com/facebook/react/blob/main/LICENSE) — MIT
- [axum LICENSE](https://github.com/tokio-rs/axum/blob/main/LICENSE) — MIT
- [tiny_http on crates.io](https://crates.io/crates/tiny_http) — MIT OR Apache-2.0
- [Python http.server](https://docs.python.org/3/library/http.server.html), [Python licence](https://docs.python.org/3/license.html) — PSF License Version 2
- [Workbox](https://github.com/GoogleChrome/workbox) — MIT
- [faster-whisper](https://github.com/SYSTRAN/faster-whisper), [CTranslate2](https://github.com/OpenNMT/CTranslate2), [OpenAI Whisper](https://github.com/openai/whisper), [whisper.cpp](https://github.com/ggml-org/whisper.cpp) — MIT, as already credited in `surfaces/vision-archive/README.md`

Founder voice memo and 6-Point CEO Foundation Plan, 26 December 2026, as locked in `docs/GALION-FOREVER-REFERENCE.md`.

---

Galion Labs · Perpetual Open MIT License · Copyright (c) 2026 Galion Labs

Copyright (c) 3000 Galion / galion-studio. The year 3000 is the maker's choice. It is not a calendar date. The real date of this page is 26 December 2026.

— Maciej Grajczyk, Galion Studio
