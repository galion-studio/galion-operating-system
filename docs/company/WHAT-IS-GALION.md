# What G.A.L.I.O.N. is

*Maciej Grajczyk, Galion Studio · 2026-11-28 (Europe/Zagreb, CET, UTC+1).*

G.A.L.I.O.N. means General Autonomous Local Intelligence Open Network. Galion is the ecosystem. Galion Studio is the maker. The owner is Maciej Grajczyk. Galion Labs is the open community, and the name on the copyright and licence lines. The licence in the trees read for this page is MIT.

Owner line, 28 November 2026: Galion is open by default. Everything we build stays MIT, free and open for everyone, and we give it back. We use only open-licensed code (MIT/Apache/BSD/MPL) and credit every project in `CREDITS.md`.

Galion is a local system. It is meant to run on the person's own computer. The CPU does the work. Private by default means the machine in front of you holds the work. When Galion does not know, it says "I don't know."

The master slogan, used whole on an editorial page: "The seamless connection with the human being, on the voice only."

This page describes the products as the repositories describe them. A price, a date, or a status below comes from one of those files. A figure that is not in them is not written here.

## The products

**Galion Operating System**, then Galion OS. A free, open-source operating system built on Linux and Rust. It is planned for laptops, desktops, and ARM boards, including Raspberry Pi. No OS image is published from this repository. `galion-init` is an in-memory prototype of the boot plan. It refuses to be PID 1. It is not an image.

**Obsidian Open Mind**, then Open Mind. The planned desktop layer inside Galion OS. Memory, tools, and agents live here. It is a Galion project. It is a different project from the Obsidian note-taking app.

**Galion One**, and **Galion Voice** inside it. Galion One is the companion. Galion Voice is the voice model inside Galion One. It is not a separate product, and it has no price of its own. The product surface is one dot. The person speaks on the "you" band. Galion answers on the "me" band. A "feeling" band may carry a few bytes of emotion when consent allows it. Consent starts denied. The clock, from `LOCKS.toml`, is 80 ms, 12.5 Hz, 24 kHz. On a product call the spoken name is Galion: "I'm Galion." It does not claim to be a person. Samantha V2 is the conversational persona: warm, curious, playful, emotionally present, intimate and respectful. Jarvis is the calm, precise command layer beside her. Both registers are in development. A live switch between them is not something to advertise as shipped.

**HORBM.** The written expansion in the knowledge repository is Heuristic Open Retrieval Brain Model, and, in the plural, Heuristic Open Retrieval Brain Models. HORBM retrieves cards. It is not a large language model. A miss answers "I don't know." Knowledge cards and the `horbm-memory` crate live in galion-knowledge. Voice, duplex, and the brain crates live in galion-one-voice. This page does not add, change, or write a knowledge card.

**Galion Knowledge.** The knowledge site and the Base World Knowledge Pack. It is memory for HORBM and for Galion Research. A claim names its source, its date, and who said it. Evidence is weighed: none, weak, moderate, or strong. Disputed views stay side by side. The pack can say it does not know. The site reads cards. It does not author the packs. V1, the Next.js app, is described as the live app until V2 is deployed. V2 is a static rebuild of the same page.

**Galion Research.** A research workspace, separate from Galion One, with its own memory. Hermes Research is the earlier name. The repository is still hermes-research. The desk can hand a voice across to Galion One. It does not draw the One dot. It does not ship a voice model, a clone, or an audio file. The notebook splits Found, Inferred, and Unknown. It does not invent a paper, a URL, a date, or a measurement. If upstreams are quiet, it continues from local knowledge and marks the answer Offline.

**Galion Labs.** The open community and research arm. Joining is free. Labs is not Plus or Ultra. The `galion-labs` GitHub organisation is a manual step for the owner. Until that step, the kit in this repository is the whole of Labs in git.

## How they connect

The programs do not discover each other. A person starts each one. Galion OS does not start the others. Galion Voice also runs on plain Linux. An OS image is not required.

The notes bind the local services to loopback. Research listens on `127.0.0.1`. The desktop default is `127.0.0.1:18181`, and only when someone passes `--listen`. The voice one-dot screen default is `127.0.0.1:7878`. The Samantha local server default in the voice notes is `127.0.0.1:7881`. Nothing in this description starts those processes.

Hermes is the research path and the centre for knowledge and tools. On the voice clock, a Hermes offer is a side band at a turn boundary. The audio tick does not ask Hermes anything. On the Galion OS Voice profile, Hermes stays off the device, outside the 80 ms path. That profile is roadmap.

Open Mind is the desktop layer the other products are planned to sit in. Its console page does not start Galion One or Hermes. Galion Knowledge holds the cards. Galion Research, at the commit the stack map read, does not load them. The voice path reads them.

The two apps the owner says are in use are Galion Research and Galion One.

## What is true, what is underway, what is later

**In the trees today.** The four living product repositories are public and MIT-licensed: galion-operating-system, obsidian-open-mind, galion-one-voice, and hermes-research. Landing pages live in `site/` as a design you can open locally. This repository does not deploy them. The research desk runs with `npm start` and is not deployed. Its deploy kit refuses `--execute`. The Open Mind desktop builds. With no flags it opens no socket. Its stack rows are staged or planned. The voice tree has a local screen, a heartbeat demo, and a loopback server. Its README says nothing in that tree has been deployed. Knowledge has cards, a schema, a truth gate, and `horbm-memory`.

**In development.** Speech engineering in the voice repository. A finished voice for Samantha, with a learned reading of emotion. The learned emotion detector is not shipped. Until it is, Galion does not claim to know a mood. The voice student model is not shipped. The home page banner calls the detector planned. The brand guide calls it in development. Both say it is not shipped.

**The voice, said as the laptop heard it.** On 28 November 2026, from 17:54 to 18:06 CET, a live test of the local voice server (binary `f4a3cb25`) heard a greeting, then a wall. "Hello" was answered from a small-talk card: "Hi there! How can I help?" "How are you" was "I don't know." The recogniser heard that line as "where you", and the gap was 720 ms. "What's your name" spoke the wrong card, `world.religion.quran-9-5`. "What is a kettle" was "I don't know." A three-sentence clip split into three turns, all misses. A ten-second ramble on the duplex socket split into four, all misses. On the Galion One page, ten seconds of speech became one utterance, then a miss. "Hmm" made no turn, which is the filler rule working. Talking over the reply did not stop it. A review the same day, four readings of the voice tree, reached one verdict: what a person heard is a card reader with a microphone. Duplex code is in the repository. A conversation partner is not what that test heard. The development plan follows the nine-step path from that review. On 28 November 2026 the owner decided to take that path: the reply pack off the speaking path, and a phrasebook in its place.

**Roadmap.** Galion OS Voice comes first: Linux, no display server, at most one dot, Hermes off the device. Hermes GUI comes later: one window, one gradient, one prompt field. Downloads wait until the first image exists. A Raspberry Pi 5 pass is not a result yet. The board commands exist. No step on the Pi 5 page has been run on a Pi 5.

**Planned.** Plus is Galion One at $20 / €20 per month. Ultra is Galion Research at $220 / €220 per month. Billing is not live. `paid_tiers` stays false. A page may show these amounts. It must not go to a checkout. Galion OS is free forever: MIT, no account, no licence key. Galion Voice has no price of its own.

## Why it matters

The person keeps the machine. A GPU is not the premise. The CPU owns the loop. The work stays MIT, and it is given back. A dependency is MIT, Apache, BSD, or MPL, and it is credited in `CREDITS.md`. Consent for emotion starts denied, and workplace and classroom emotion recognition stay outside the project. A claim has to name its source, its date, and who said it. A thin answer is allowed to be thin. Unknown is a complete answer. A stock sentence of comfort is outside the persona.

That is the aim. The conversation on 28 November did not meet it. This page says so.

## Where these statements live

- This repository: `README.md`, `LICENSE`, `docs/ARCHITECTURE.md`, `docs/STACK-MAP.md`, `docs/brand/BRANDING-V2.md`, `docs/voice-profile/README.md`, `docs/voice-profile/voice-first.md`, `docs/PI5.md` as cited by `docs/ARCHITECTURE.md`, `labs/README.md`, `labs/GOVERNANCE.md`, `desktop/ux/README.md`, `site/index.html`.
- `galion-studio/galion-one-voice`: `README.md`, `docs/horbm/README.md`. The 28 November test is the owner's record of the live local server that afternoon. The four-reading review is the note dated 28 November 2026 that this plan follows.
- `galion-studio/galion-knowledge`: `README.md`. Card counts in `docs/deep-dive/horbm.md` are a snapshot at knowledge commit `761a7f22`, not a live census.
- `galion-studio/hermes-research`: `README.md`.
- The open-by-default paragraph is the owner's line of 28 November 2026. It is not a sentence copied from the brand guide. The brand guide already says the operating system is MIT and free forever.

Copyright (c) 3000 Galion / galion-studio. The year 3000 is the maker's choice. It is not a calendar date. The real date of this page is 28 November 2026.

— Maciej Grajczyk, Galion Studio
