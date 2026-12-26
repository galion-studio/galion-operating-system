# One-interface manifesto

*Galion Studio · 26 December 2026 (Europe/Zagreb, CET, UTC+1).*

This page is the architecture manifesto for one adaptive interface across every screen. It sits in `docs/vision-one-interface/` so the rest of the tree stays untouched. Status words follow [Branding V2](../brand/BRANDING-V2.md): **in development** means underway and unfinished; **roadmap** means a later profile or image; **planned** means a price or a host that is written down and is not on sale. A goal is a direction. A goal is not a ship date.

G.A.L.I.O.N. means General Autonomous Local Intelligence Open Network. Galion is the ecosystem. Galion Studio is the maker. The owner is Maciej Grajczyk. The licence is MIT. Galion OS is free forever.

The master slogan, used whole: "The seamless connection with the human being, on the voice only."

## Point zero

The work starts from rules that already govern this studio. If a piece is not needed, it should not exist. First make it work, then make it beautiful. The CPU owns the loop. The person's machine holds the work. Laptop files for this line stay under `G:\galion\`. A claim names its source. When Galion does not know, it says `"I don't know."` Open work is reused under MIT, Apache-2.0, BSD, or MPL, and credited. What Galion builds stays MIT, free, and open.

This repository already names the quiet surface. The root [README](../../README.md) says: one window, one gradient, one prompt field. Galion OS Voice is one dot. The Hermes GUI is that later window. [THE-WORLD.md](../company/THE-WORLD.md) says the operating system, the desktop, the apps, and the voice should feel like one product. This manifesto extends that quiet surface to every screen the person already carries. It does not pretend those screens already run Galion.

## 1. The problem

Windows, Linux, macOS, Android, smart TVs, and smartwatches sit in one sphere of operating systems. Each one asks the person to learn a different maze of buttons, menus, settings trees, and app drawers. The same intent — play this, find that, remind me, call home — is buried under a different control on each device. The person spends attention on the interface. The work waits.

Galion's answer is one adaptive companion surface. The person types or speaks. The companion does the work in front of them, and asks first before anything important. The surface changes with the screen. The companion stays one presence.

That answer is a direction. It is not a finished product. [WHAT-IS-GALION.md](../company/WHAT-IS-GALION.md) records what a person can use today: public trees that run on the owner's machine, a research desk on loopback, an Open Mind desktop that builds, a voice tree with a local screen, and no published OS image. On 28 November 2026 a live local voice test heard a greeting, then a wall. The review called what a person heard a card reader with a microphone. Honesty about that test is part of this manifesto. A quiet interface that cannot yet hold a conversation is still the work.

Button sprawl is the problem this page names. The current trees do not publish a button count for Windows, Linux, macOS, Android, a smart TV, or a smartwatch. This page does not invent one.

## 2. Three layers

The one-interface system is three layers. Each layer has one job. A layer that starts doing another layer's job is extra, and extra should not exist.

```text
person  ->  (a) one adaptive surface, --u
        ->  (b) one primary agentic companion core
        ->  (c) HORBM, CPU compiler and decompiler over sourced data
```

Hermes stays the research path and the centre for knowledge and tools. On the 80 ms voice clock, Hermes is a side band. The audio tick does not ask Hermes anything. That split stays. The companion core may offer a turn to Hermes at a boundary. It does not put a generative model on the tick so that talk "just works."

### 2a. One adaptive surface: `--u`

`--u` is the name this manifesto gives the viewport. One companion surface. Four screen classes: desktop, phone, TV, watch. The same intent. A layout that fits the glass in front of the person.

This repository does not yet define `--u` in code, in a token file, or in another document. The name is introduced here so later notes in this folder can share it. Until a file implements it, `--u` is a design name.

What already exists, and what `--u` must keep:

| Screen class | What Galion already writes down | What `--u` would add | Status |
|---|---|---|---|
| Desktop, laptop | Hermes GUI: one window, one gradient, one prompt field. Open Mind console on `127.0.0.1:18181`. Ground `#0A0A0C`, amber `#F5A524`, violet `#7C3AED`, dot `#F5F5F7`. | The same companion, without a second maze of settings. | Roadmap. No OS image is published. |
| Voice-first machine | Galion OS Voice: no display server, at most one dot on `/dev/fb0`. | The same companion, with the screen reduced to the dot. | Roadmap. The image is not built here. |
| Phone | Galion Research history records a phone layout at 360 px ([STACK-MAP.md](../STACK-MAP.md), hermes-research PR 41). The landing pages use a device-width viewport. | One companion layout that stays usable at phone width. | In development as a research-desk layout. Not an Android OS. |
| TV | No Galion OS note in this repository describes a TV profile. | A ten-foot surface: large type, few targets, voice first, the same companion. | Roadmap. Unspecified in current trees. |
| Watch | No Galion OS note in this repository describes a watch profile. | A glance surface: one line, one action, the same companion. | Roadmap. Unspecified in current trees. |

`--u` adapts density, type size, and input. It keeps one gradient, one presence, and one prompt or one spoken turn. It does not grow a second product for each device. A developer console remains a developer tool. It is not the interface.

The first image profile stays Galion OS Voice. The later profile stays the Hermes GUI. Phone, TV, and watch are later `--u` classes on the same companion. They are not a promise that Galion already replaces Windows, macOS, Android, a TV OS, or a watch OS. Galion OS today is a Linux and Rust direction. The Windows laptop path in this repository is Ubuntu under WSL on `G:\galion`. That installer does not build the Galion OS image.

### 2b. One primary agentic companion core

The companion is the centre of the machine. The spoken name on a product call is Galion: "I'm Galion." It does not claim to be a person.

Two registers already named in the brand guide:

- **Samantha**, warm. Curious, playful, emotionally present. Intimate and respectful. Often two sentences. One, when one is the whole truth. A wandering, human, feeling-shaped turn prefers Samantha.
- **Jarvis**, command. Calm, precise, dry, brief, exact. A fact before a flourish. A command or a task prefers Jarvis. When the weight of a moment rises, he gets quieter and stays exact.

An explicit request from the person wins and stays. Both registers are in development. A live session that switches between them is specified in the voice repository. It is not a finished behaviour to advertise as shipped. The learned emotion detector is not shipped. Until it is, Galion does not claim to know a mood. Empathy, when it is present, is a live process from real signals. A stock sentence of comfort is outside the persona. Consent for a mood read starts denied.

The companion is agentic in a bounded sense. It can take a turn, look something up, and ask before a privileged action. Money is denied on the voice profile notes. The voice does not unlock a privileged action by itself. The 28 November test did not show a companion that could hold ordinary talk. Duplex code exists in the voice tree. A conversation partner is not what that test heard.

Galion One is the companion product. Galion Voice is the voice model inside Galion One. Galion Research is a separate desk, with its own memory, and no voice model. The two apps the owner says are in use are Galion Research and Galion One. The one-interface vision keeps one companion presence on the surface. Research remains a desk the companion can hand a hard question to. The gap string `ask_galion_research` in the knowledge crate is a label. It is not an HTTP client.

### 2c. HORBM: CPU compiler and decompiler over sourced data

HORBM is the written name in the repositories. The expansions in git are Heuristic Open Retrieval Brain Model, and Heuristic Open Retrieval Brain Models. On a voice call the owner said "HRRVM". No `HRRVM` string was found in the cloned trees. No second expansion is invented here.

In this manifesto, HORBM is the CPU engine under the companion. It compiles raw structured, sourced data into a turn the surface can show or speak. It decompiles a person's turn into a structured query: normalised text, a lookup key, a hit list, or a miss. The output is inspectable. A hit names the card or the phrasebook line. A miss is exactly `"I don't know."`

That compiler and decompiler picture is the vision for the engine. The trees today show a retrieval stack, not a finished compiler:

- `galion-knowledge` holds card JSON and the Rust crate `horbm-memory`. A query returns at most four hits. A miss answers `"I don't know."` The crate does not call an API model.
- At knowledge commit `761a7f22`, a count found 90 JSON files under `v2/data/cards/horbm` and 1416 under `v2/data/cards/world`. Those counts are a snapshot. They are not a live census.
- The retrieval brain crate named `horbm` is not in `galion-knowledge` and not in `galion-one-voice`. The voice bridge uses `FakeEngine`. The seam returns `seam:horbm-not-landed`.
- Galion Research, at the commit the stack map read, has no HORBM client.

The lineage this vision points at is retrieval conversation: a reply chosen from stored human or sourced lines, matched against context, rather than a sentence invented by a large model. Two public systems belong in that history, with dates taken from their own publishers:

- Cleverbot, by Rollo Carpenter. The official site says the AI was born in 1988, and that Cleverbot.com started in 2006. The program compares the conversation with stored conversations and chooses a reply fuzzily. [Cleverbot.com](https://www.cleverbot.com/)
- XiaoIce, from Microsoft. The Microsoft Asia-Pacific R&D milestones page records the beta published to all users on 29 May 2014. The 2018 design paper describes Core Chat as candidate generation and ranking, with candidates retrieved from paired conversation databases or produced by a neural generator. [Microsoft APRD milestones](https://www.microsoft.com/en-us/aprd/aboutus/milestones), [Zhou, Gao, Li, and Shum, arXiv:1812.08989](https://arxiv.org/abs/1812.08989)

A brief for this manifesto named a 2012 XiaoIce and Cleverbot retrieval lineage. The publisher dates above do not support 2012 as the launch year of either system. HORBM is not a copy of Cleverbot or XiaoIce. It does not learn from every stranger's chat. It does not run as a cloud social bot. The useful inheritance is narrower: retrieval from stored lines, context as part of the match, and a reply that can be traced to a stored record.

HORBM stays local-first, CPU-first, and deterministic enough to audit. The same query against the same index should yield the same hits. Ranking rules belong in source, not in a hidden weight file the person cannot inspect. Conversational responsiveness is the aim of the duplex loop: listen, answer, stop when the person talks over the reply. That aim is the laptop gate in [DEVELOPMENT-PLAN.md](../company/DEVELOPMENT-PLAN.md). It is not a claim that the 28 November run already felt like a duplex model.

## 3. Honest engineering boundaries

A manifesto that hides the limits is propaganda. These are the limits.

### What HORBM does better than a heavy black-box LLM, on the terms Galion cares about

- **A miss can be exact.** A retrieval engine can refuse. The product rule is `"I don't know."` A model that writes a new sentence can sound sure while it guesses. [INVESTOR-QA.md](../company/INVESTOR-QA.md) states that difference as mechanical, without a scored bake-off.
- **A hit can be sourced.** Knowledge cards name a source, a date, and a speaker. Evidence is weighed. Disputed views stay side by side. The research desk keeps Found, Inferred, and Unknown apart, and does not invent a paper, a URL, a date, or a measurement.
- **The loop can stay on the CPU.** The voice clock is 80 ms. A cloud round trip is the wrong place for that clock. The owner's rule for the voice path is no GPU and no paid API.
- **The person can inspect the store.** Cards, a phrasebook the owner writes, and a local index are files. A closed remote model is not.
- **Privacy follows the machine.** Loopback binds, consent denied at the start, and a microphone that is opt-in on the desktop are the shapes the notes already write down.

These are design properties. They are not a measured win against a named commercial model. No such comparison is published here.

### What HORBM does not pretend to do

- It does not invent a fluent paragraph to cover a hole in the cards.
- It does not speak a knowledge card on a loose cover match. The development plan says a card is spoken only on an exact title or alias. A cover match returns `"I don't know."`
- It does not treat other people's research dialogues as Galion's voice. DailyDialog, EmpatheticDialogues, Blended Skill Talk, PersonaChat/ConvAI2, and OpenSubtitles-en stay research-only and off the product speaking path.
- It does not claim a mood. The learned detector is not shipped.
- It does not learn in silence. Memory and learn stay opt-in. Withdraw has to leave none.
- It does not replace Hermes for long research, tools, or a cited desk. Those stay the research path, off the 80 ms tick.
- It does not, today, exist as a linked brain crate. Until that crate lands, the voice path that says HORBM is linked is false.
- It does not write knowledge cards from a conversation. Card changes go through knowledge review.

### `"I don't know."` truth discipline

Unknown is a complete answer. A thin answer is allowed to be thin. A wrong card is worse than a miss. On 28 November, `"what's your name"` spoke the wrong card `world.religion.quran-9-5`. That failure is recorded because it happened. The honesty rule held on the turns that missed. The conversation did not.

The phrasebook the owner writes is about fifteen lines in the current plan. It will not answer a new sentence. That miss is `"I don't know."` Pretending otherwise is the failure this work refuses.

Wikipedia is not a knowledge source for this work. A claim still names its source, its date, and who said it. A missing source stays unsourced.

### Local-first privacy

The machine in front of the person holds the work. Services the notes describe bind `127.0.0.1`. A non-loopback listen is refused in those paths. The desktop microphone is opt-in. The label says the audio is not saved and is not sent. Consent starts denied. Workplace and classroom emotion recognition stay outside the project.

Local-first is the shape of the system. A later public deploy would be a new decision. This page does not pretend the loopback rule survives a public host on its own.

Real numbers only. A figure that was not measured is **not measured**. A cloud VM number is not a laptop result. This manifesto reports no new benchmark.

## 4. Phased ship roadmap

A phase is done when a file in a Galion repository, or a laptop measurement, records it as done. This roadmap uses no calendar dates. The owner's laptop is the real gate: Windows plus WSL Ubuntu, files under `G:\galion\`.

The phases below follow work the repositories already name, then the `--u` classes this manifesto adds. Later phases wait on earlier honesty. A TV mock-up does not close the voice gate.

### Phase A — Make HORBM talk for real

**Status:** in development. The 28 November 2026 laptop test did not pass.

Ship the nine-step path in [DEVELOPMENT-PLAN.md](../company/DEVELOPMENT-PLAN.md): honest timers, the reply pack off the speaking path, an owner-written phrasebook, cards spoken on title or alias only, barge-in that stops the sound, and a test server on `127.0.0.1:7882`. The live service on port 7881 stays up. Proof is a laptop run. The pass bar already written for that work stays the bar. This page does not add a new number.

Grounding repos: `galion-studio/galion-one-voice`, `galion-studio/galion-knowledge`.

### Phase B — Learning, only with consent

**Status:** planned as the next phase in the development plan. The 28 November test did not show a granted learn.

Remember and learn stay opt-in. A session that has not granted memory stores no person row. Phrasebook lines grow only when the owner accepts them. Knowledge cards change only through knowledge review. The voice process does not write `GALION_HORBM_KNOWLEDGE`.

Grounding repos: `galion-studio/galion-one-voice`, `galion-studio/galion-knowledge`.

### Phase C — Galion OS Voice, the first image

**Status:** roadmap. No image is published. `galion-init` is an in-memory prototype. It refuses to be PID 1.

Linux, then static musl `galion-init` as PID 1, then ALSA, then `galion-voiced`. No display server. At most one dot. Hermes stays off the device, outside the 80 ms path. Downloads wait until the first image exists. A Raspberry Pi 5 pass is not a result yet. The board commands exist. No step on the Pi 5 page has been run on a Pi 5.

`--u` on this phase is the one-dot class of the same companion.

Grounding repo: `galion-studio/galion-operating-system`. Voice program: `galion-studio/galion-one-voice`.

### Phase D — Hermes GUI and the Open Mind desktop

**Status:** roadmap for the image profile. The Open Mind desktop binary is in the public tree. Stack rows are staged or planned. The page does not start the stack. The test the desktop README names is that nothing is live.

One window, one gradient, one prompt field. Hermes at the centre of the screen for knowledge and tools. Which Hermes binary is an owner pick. This manifesto does not pick it. The first-start screen in the desktop session notes offers Galion One, Galion Research, and Desktop, all on loopback. That screen is proof only when those addresses are the real programs.

`--u` on this phase is the desktop class: one companion surface, not a return of menus and folders.

Grounding repos: `galion-studio/galion-operating-system`, `galion-studio/obsidian-open-mind`, `galion-studio/hermes-research`, `galion-studio/galion-one-voice`.

### Phase E — `--u` on the phone

**Status:** roadmap as an OS surface. A 360 px research-desk layout is already on the hermes-research history. That layout is not Galion on Android.

The phone class keeps the same companion, the same prompt or spoken turn, and the same honesty rule. It does not grow a phone-only settings maze. Galion Voice already runs on plain Linux. An OS image is not required to use the voice program. A phone build of that program is a later decision, and it is not recorded as done.

Grounding: hermes-research phone layout at 360 px; Galion One and Galion Voice in `galion-one-voice`.

### Phase F — `--u` on TV and watch

**Status:** roadmap. Current Galion OS notes do not specify a TV profile or a watch profile.

TV: ten-foot type, voice first, few targets, the same companion. Watch: one line, one action, the same companion. Both classes wait on a companion that can already talk on the laptop. Drawing a watch face before HORBM can answer ordinary talk would repeat the 28 November mistake: a surface, and nothing honest to say.

No existing Galion repository is a TV OS or a watch OS. This phase does not invent one.

### Phase G — One companion across the sphere, still local

**Status:** goal.

The long direction is one adaptive interface on the screens people already own, driven by one companion core, with HORBM under it. Galion OS remains the free Linux system. Other hosts, if they come, run the companion. They do not get a second personality, a second knowledge store, or a cloud brain. Plus and Ultra stay planned prices. Billing is not live. `paid_tiers` stays false. Galion OS stays free forever.

A user count, a revenue, a partner, and a date for this phase are not published. This page states none.

## What stays true

- If it is not needed, it should not exist.
- First make it work, then make it beautiful.
- Rust, CPU, local-first. Laptop files under `G:\galion\`.
- Real data only. No fabricated benchmarks.
- Reuse open building blocks. Credit them.
- MIT, free, and open. The licence file is not edited from this folder.
- `"I don't know."` is a complete answer.
- The 28 November 2026 voice test is part of the record. The conversation did not pass.

This folder adds vision notes only. It does not change `galion-init`, the voice locks, the knowledge cards, or the licence.

## Sources

Repository files this page relies on:

- [README.md](../../README.md), [LICENSE](../../LICENSE)
- [docs/ARCHITECTURE.md](../ARCHITECTURE.md), [docs/STACK-MAP.md](../STACK-MAP.md)
- [docs/brand/BRANDING-V2.md](../brand/BRANDING-V2.md)
- [docs/voice-profile/README.md](../voice-profile/README.md), [voice-first.md](../voice-profile/voice-first.md), [hermes-later.md](../voice-profile/hermes-later.md)
- [docs/company/WHAT-IS-GALION.md](../company/WHAT-IS-GALION.md), [THE-WORLD.md](../company/THE-WORLD.md), [DEVELOPMENT-PLAN.md](../company/DEVELOPMENT-PLAN.md), [INVESTOR-QA.md](../company/INVESTOR-QA.md)
- [docs/deep-dive/horbm.md](../deep-dive/horbm.md), [GLOSSARY.md](../deep-dive/GLOSSARY.md)
- `galion-studio/obsidian-open-mind`, `galion-studio/galion-one-voice`, `galion-studio/hermes-research`, `galion-studio/galion-knowledge`, as cited by the stack map and the deep dive

Public sources for the retrieval lineage, read 26 December 2026:

- [Cleverbot.com — About Cleverbot](https://www.cleverbot.com/)
- [Microsoft Asia-Pacific R&D Group milestones](https://www.microsoft.com/en-us/aprd/aboutus/milestones)
- [Zhou, Gao, Li, and Shum. The Design and Implementation of XiaoIce, an Empathetic Social Chatbot. arXiv:1812.08989](https://arxiv.org/abs/1812.08989)

Copyright (c) 3000 Galion / galion-studio. The year 3000 is the maker's choice. It is not a calendar date. The real date of this page is 26 December 2026.
