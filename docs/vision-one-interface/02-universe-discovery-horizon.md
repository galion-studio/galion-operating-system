# Universe discovery horizon

*Galion Studio · 26 December 2026 (Europe/Zagreb, CET, UTC+1).*

This page connects Galion's day-one foundation to its long-horizon mission: the discovery of the universe, built together by Maciej, Galion, and Samantha. It sits in `docs/vision-one-interface/` beside [the one-interface manifesto](01-one-interface-manifesto.md). Status words follow [Branding V2](../brand/BRANDING-V2.md): **in development** means underway and unfinished; **roadmap** means a later profile or image; **planned** means a price or a host that is written down and is not on sale. A goal is a direction. A goal is not a ship date.

G.A.L.I.O.N. means General Autonomous Local Intelligence Open Network. Galion is the ecosystem. Galion Studio is the maker. The owner is Maciej Grajczyk. The licence is MIT. Galion OS is free forever.

The master slogan, used whole: "The seamless connection with the human being, on the voice only."

## Point zero

The work starts from rules that already govern this studio. If a piece is not needed, it should not exist. First make it work, then make it beautiful. The CPU owns the loop. The person's machine holds the work. Laptop files for this line stay under `G:\galion\`. A claim names its source, its date, and who said it. When Galion does not know, it says `"I don't know."` Open work is reused under MIT, Apache-2.0, BSD, or MPL, and credited. What Galion builds stays MIT, free, and open.

[THE-WORLD.md](../company/THE-WORLD.md) already names the scientific stance this page extends. Civilisation moves closer to answers by asking the questions. Often the missing piece is the question that would make an answer possible. Open questions stay visible. A thin answer is allowed to be thin. Research keeps Found, Inferred, and Unknown apart. Knowledge is built without agendas.

The one-interface manifesto names the quiet surface and the three layers under it. This page asks what that surface is for, once the companion can tell a verified fact from a hole. The long answer is discovery. The short answer is the same honesty rule, kept while the questions get harder.

This page does not pretend Galion already explores the cosmos. [WHAT-IS-GALION.md](../company/WHAT-IS-GALION.md) records what a person can use today. On 28 November 2026 a live local voice test heard a greeting, then a wall. The review called what a person heard a card reader with a microphone. That record stays. A discovery programme that hides it would already have failed.

## 1. Why truth, and `"I don't know."`, are the foundation of discovery

New physics, new biology, and a clearer map of the cosmos sit on a boundary. On one side is a claim that can be traced to a primary source, a measurement, or a document. On the other side is a hole. Discovery begins at that boundary. A system that cannot mark the boundary cannot find what is still unknown.

A model that writes a new sentence can sound sure while it guesses. [INVESTOR-QA.md](../company/INVESTOR-QA.md) states that difference as mechanical, without a scored bake-off. Fluency fills a hole with a plausible paragraph. Propaganda fills a hole with a finished story. Neither is a foundation for science. A wrong card spoken as if it were Galion is worse than a miss. On 28 November, `"what's your name"` spoke the wrong card `world.religion.quran-9-5`. That failure is recorded because it happened.

Galion Knowledge already writes the card rule. A claim names its source, its date, and who said it. Evidence is weighed: `none`, `weak`, `moderate`, or `strong`. `claim_type` is `fact`, `interpretation`, `opinion`, or `contested`. Disputed views stay side by side. A card with no source stays `unsourced - needs review`. The truth gate checks a card. It does not author the card, invent a source, or raise an evidence label. Wikipedia and its mirrors are rejected as sources. Unknown stays unknown.

HORBM retrieves cards. It is not a large language model. A miss answers `"I don't know."` The crate `horbm-memory` returns at most four hits. Each knowledge hit carries `source`, `date`, `said_by`, `claim_type`, and `evidence`. A contested card also carries `contested_views`. An empty speaker or date is the literal `unknown`. The crate does not call an API model. A knowledge miss can still log a gap. The gap log is a queue for a later card. It is not itself a fact.

Galion Research keeps the same split on a harder question. The notebook has three piles: Found, Inferred, and Unknown. The desk does not invent a paper, a URL, a date, or a measurement. When upstreams are quiet, the answer is marked Offline and citations stay empty.

The manifesto describes HORBM as a CPU compiler and decompiler over sourced data. That picture is the vision for the engine. The trees today show a retrieval stack, with a brain crate now present in the voice repository. `galion-knowledge` holds card JSON, the truth gate, and `horbm-memory`. On 26 December 2026, `galion-one-voice` holds `horbm/crates/horbm` and related crates. The bridge README says feature `horbm` compiles `HorbmEngine`, and that unset `GALION_HORBM_*` variables leave `say` on `FakeEngine`. The same README says `Brain::open` in the pipeline orchestrator still returns `horbm is not linked`. Galion Research, at the commit the stack map read, has no HORBM client. The last live conversation recorded in this repository's company notes remains the 28 November 2026 laptop test. A crate on disk is not a passed conversation. A discovery horizon that skipped those gaps would be a slogan.

What the compiler picture asks for, and what discovery needs, is the same inspectable loop:

1. **Decompile** a person's turn into a structured query: normalised text, a lookup key, a hit list, or a miss.
2. **Compile** a hit into a turn the surface can show or speak, with the card id, the source, the date, and the speaker still attached.
3. **Refuse** when the store has no covering line. The spoken and written miss is exactly `"I don't know."`
4. **Keep the hole visible.** A gap is a research queue. It is not an invitation to invent.

Determinism matters here. The same query against the same index should yield the same hits. Ranking rules belong in source. A person, a lab, and a later reviewer can reopen the card, the revision archive, and the gap. A closed remote model cannot offer that reopen.

`"I don't know."` is a complete answer. It is also a map pin. Every honest miss is a place where humanity, or this pack, still lacks a sourced line. Discovery is the work of turning some of those pins into reviewed cards, and of leaving the rest marked unknown.

## 2. From one laptop to the big expanse

The path is three phases. A phase is done when a file in a Galion repository, or a laptop measurement, records it as done. This roadmap uses no calendar dates. The owner's laptop is the real gate: Windows plus WSL Ubuntu, files under `G:\galion\`. A cloud VM number is not a laptop result. This page reports no new benchmark.

```text
G:\galion  ->  local .horbm packs  ->  open MIT discovery nodes
   now              lab scale                 federated, still local-first
```

### Phase 1 — Now: Knowledge v2.0.0, a HORBM text companion, and one adaptive interface

**Status:** in development. Pieces exist. The conversation a person can hold with Galion is still the open gate.

Three foundations belong in this phase.

**Galion Knowledge `v2.0.0`.** The GitHub release `Galion Knowledge v2.0.0` was published on 26 December 2026, tag `v2.0.0`, commit `823e7ab`. The release note records a laptop verification on GALION-STUDIO dated 24 December 2026: 2,201 knowledge cards (`2,041` base + `160` shard cards) and `0` hard validation errors. The same note records a local bundle verified on that machine: `galion-knowledge-v2.0.0.tar.gz` at 13,083,296 bytes, `galion-knowledge-v2.0.0.zip` at 17,415,841 bytes, `SHA256SUMS` OK, and `start-windows.bat` included. The note also says the prebuilt archives from `G:\galion` will be uploaded to the GitHub release on the next laptop sync. When this page was written, the GitHub release asset list was empty. A stranger who needs the archive still depends on that laptop sync, or on building from the tagged source. The V2 site is an offline static pack. `serve.py` binds `127.0.0.1`. A card shows the claim, the source, the date, and the speaker. A missing card returns 404.

The seeded shards in the knowledge tree are `first-aid` (57 cards), `history-primary-documents` (52), and `physics-engineering` (51). The catalog names further shards, including chemistry, astronomy, mathematics, and organisms, with primary-source hosts a later seed would draw on. Those unseeded shards have no cards yet. The shard catalog is a map of depth. It is not a claim that the depth is already on disk.

**A HORBM text companion.** The first honest companion path is text. A person types a question. HORBM, or the knowledge index it searches, returns a sourced hit or `"I don't know."` The surface shows the claim and keeps provenance behind **Show more**. Voice remains the master connection. The 28 November test is why text comes first for discovery work: a typed turn can be inspected, repeated, and compared with the card file. The voice clock stays 80 ms. Hermes stays off that tick. A text companion that already tells the truth is more useful to a lab than a spoken companion that still misses ordinary talk.

The layout engine in `surfaces/layout-engine/` already names this shape. Chat shows a conversation stream and one input bar. A miss in chat is the line `I don't know.` Card mode puts sourced facts up front. Demo payloads are labelled. The preview replies are demo lines. They are not a live HORBM link.

**One Adaptive Interface.** The manifesto names `--u` as the viewport unit for one companion surface. This repository now carries local previews of that surface:

| Piece | What it is today | What it is not |
|---|---|---|
| `surfaces/adaptive-shell/` | Offline preview. One window, one prompt, one `--u` unit. Forms: desk, hand, room, glance. | A live model. Replies are labelled demo state. |
| `surfaces/layout-engine/` | Deterministic modes: ambient, chat, card, action. | A linked HORBM brain. |
| `surfaces/input-adapters/` | Desktop, TV, watch, and touch intents. In development. | A shipped image profile. |

Galion OS Voice and the Hermes GUI remain the image profiles in the root README. No OS image is published. `galion-init` is an in-memory prototype. It refuses to be PID 1.

Phase 1 is done for discovery only when a person on the laptop can open Knowledge `v2.0.0`, ask a typed question, and receive either a card that still names its source or exactly `"I don't know."` The adaptive surface can host that turn. The 28 November voice gate remains its own gate. A shell with demo replies leaves both gates open.

Grounding: `galion-studio/galion-knowledge` release `v2.0.0`; this repository's `surfaces/` previews and [01-one-interface-manifesto.md](01-one-interface-manifesto.md); `galion-studio/galion-one-voice` for the later spoken path.

### Phase 2 — Personal and lab-scale `.horbm` primary-source packs

**Status:** goal. The card schema, the shard manifest, and the truth gate already exist. A portable pack format named `.horbm` is not in the trees this page read. Until a file implements that name, `.horbm` is a design name for a local primary-source pack.

Phase 2 takes the Knowledge rules off the studio pack and onto the person's own machine, and onto a lab bench. The subjects named for this phase are physics, biology, astronomy, mathematics, and engineering. The knowledge catalog already points at primary hosts for those fields: NIST and BIPM for constants and units, NASA Glenn for working equations, NASA Science and JPL for astronomy, OEIS and arXiv for mathematics, ITIS and Catalogue of Life for organisms, IUPAC and the NIST Chemistry WebBook for substances. A later pack uses those hosts, or other primary documents the reviewer actually opened. It does not use Wikipedia.

A `.horbm` pack, when it exists, should be a file a person can copy, hash, and inspect:

- Card JSON that already matches the published schema: source, date, speaker, claim type, evidence, contested views.
- A manifest with a sha256, in the same spirit as `galion-shard-manifest/1`. A file that does not hash to the manifest row is not the pack.
- An append-only revision trail. A correction publishes a new pack. The old bytes stay readable.
- A gap list: questions the pack cannot answer, kept as unknown.
- A local compile step on the CPU. `horbm-memory import` already builds an index from card files. A later compiler can write `.horbm` from those same reviewed cards. The compile is deterministic. The decompile is a query that returns hits or a miss.

Personal packs hold what one person or one household has reviewed. Lab-scale packs hold what a bench has measured or what a group has opened from primary literature. Both stay under the person's or the lab's disk. On Maciej's laptop that disk is `G:\galion\`. Consent still starts denied for anything about a person. A lab measurement is a source. A conversation is not a measurement.

Card generation, when a tool is used, stays extractive. The knowledge credits already describe a runner that can draft from opened passages. A draft that cannot point at a sentence stays a miss. A generated card still waits for review and the truth gate. The voice process does not write `GALION_HORBM_KNOWLEDGE`. The same rule holds for a lab pack: a live call does not author science.

Phase 2 is done for one field when a pack for that field can be compiled locally, queried offline, and shown with provenance, and when a miss still says `"I don't know."` Five fields are the named set. They do not have to land on the same day. An unseeded astronomy shard is still unseeded until cards exist.

What this phase will not do:

- It will not treat a secondary encyclopedia as a primary source.
- It will not freeze a moving series, such as an ephemeris or a yearly inventory, inside a pack that is never dated.
- It will not ship a procedure for making a harmful agent. The chemistry shard note already draws that line.
- It will not put a paid API or a cloud model on the compile path.

Grounding: `galion-knowledge` schema, truth gate, shards, and `horbm-memory`; laptop root `G:\galion\`.

### Phase 3 — Open MIT federated discovery nodes

**Status:** goal.

Phase 3 is many machines, each still local-first, sharing open packs. A node is a person's laptop, a lab box, or a small board that can hold a core pack and the shards it has chosen. Galion Labs is the open community arm. Joining is free. The `galion-labs` GitHub organisation is a manual step for the owner. Until that step, the kit in this repository is the whole of Labs in git.

A discovery node, in this vision, does four jobs:

1. **Explore real open datasets** that the node has actually loaded: a pack, a public primary table, a lab's own reviewed measurements.
2. **Flag contradictions.** When two sourced cards disagree, both stay. The node records the pair. It does not pick a winner by fluency.
3. **Map what is still unknown.** Gap logs from many nodes become a public queue of questions, each with a date and a pack id. The queue is not a profile of the people who asked.
4. **Publish only reviewed packs.** A card still needs a source, a date, a speaker, and the truth gate. MIT stays the licence of the Galion code. Source text keeps its own licence. The knowledge credits already say a CC BY-SA passage keeps the share-alike duty, and that the runner does not relicense source text as MIT.

Federation here means copies of open packs, hashes, and contradiction notes. It does not mean a cloud brain, a paid API, or a hidden ranker. The person's machine still holds the work. A node that cannot reach another node continues from local knowledge and marks the answer Offline. Loopback remains the default bind for services on one machine. A public host, if one is ever chosen, is a new decision. This page does not make it.

Humans and companions explore together on those nodes. The companion retrieves, cites, and refuses. The human opens the source, repeats the measurement, and decides whether a new card may be written. Samantha can ask the next question. Jarvis can keep the command short. Neither register invents a finding.

Phase 3 is a goal. A node count, a dataset census, and a date are not published. This page states none.

What stays out of this phase:

- A central Galion server that answers for every node.
- A vote that turns a contested claim into a fact.
- A scrape of Wikipedia to fill a gap.
- A claim that Galion has discovered new physics. Discovery is the work. A result is a paper, a measurement, or a reviewed card. This page records none.

## 3. Working together as Galion

The work is done together: Maciej, Galion, and Samantha. Each part has a job. A part that starts doing another part's job is extra.

**Maciej, founder intuition.** The owner asks the question that is not yet in the pack. He holds the laptop gate. He writes the phrasebook. He reviews cards. He decides what ships. Intuition is allowed to point. It is not allowed to publish. A hunch becomes a card only after a source, a date, a speaker, and review. The 28 November record is his measurement of the live local server. Later discovery work keeps that habit: the machine in front of him is the gate.

**Galion, deterministic local CPU tooling.** Galion is the ecosystem and the spoken name on a product call: "I'm Galion." It does not claim to be a person. Under that name sit the tools that can be audited: Knowledge cards, the truth gate, `horbm-memory`, the research desk's Found / Inferred / Unknown split, loopback services, and the local surface. The same query against the same index should yield the same hits. A miss is `"I don't know."` A gap is logged. A revision is appended. The CPU owns the loop. Files stay under `G:\galion\` on the owner's laptop.

**Samantha, companion intelligence.** Samantha V2 is the conversational persona of Galion One and Galion Voice. She is warm, curious, and playful. She is emotionally present, intimate, and respectful. Often two sentences. One, when one is the whole truth. Curious before clever. A wandering, human, feeling-shaped turn prefers Samantha. A command or a task prefers Jarvis, the calm, precise register beside her. Both registers are in development. A live switch between them is not a finished behaviour to advertise as shipped. The learned emotion detector is not shipped. Until it is, Galion does not claim to know a mood.

Samantha's part in discovery is to keep the person company at the boundary. She can ask what was measured. She can read a sourced line. She can say `"I don't know."` and leave the hole open. She does not fill silence with a guessed cosmos. A stock sentence of comfort is outside the persona. Care is honesty.

The collaboration rule is short enough to keep:

| Who | May do | May not do |
|---|---|---|
| Maciej | Ask, measure, review, accept or refuse a card | Treat a hunch as a published fact |
| Galion tooling | Retrieve, hash, gate, log a gap, refuse | Invent a citation, a date, a speaker, or a measurement |
| Samantha | Ask, accompany, speak a sourced line or the miss | Fake certainty, fake a mood, or speak a stranger's sentence as Galion |
| Galion Research | Keep Found, Inferred, and Unknown apart | Invent a paper, a URL, a date, or a measurement |

Hermes stays the research path and the centre for knowledge and tools. On the 80 ms voice clock, Hermes is a side band. A hard discovery question can be handed to the research desk. The gap string `ask_galion_research` in the knowledge crate is a label. It is not an HTTP client. Until a real client exists, that handoff is a person's act.

Open by default still holds. Everything Galion builds stays MIT, free and open, and is given back. Every open project used is credited. Discovery that cannot be inspected by someone else is a private notebook. Galion's aim is a notebook that can be reopened.

## What this horizon refuses

- A finished story that was never true.
- A hallucinated paragraph covering a hole in the cards.
- Wikipedia as a knowledge source for this work.
- A cloud model on the voice path, or on the compile path for a `.horbm` pack.
- A GPU as the premise. The CPU owns the loop.
- Fake dates, fake user counts, and fake discovery results.
- Editing knowledge cards from a conversation.
- Calling a demo surface a live companion.

## What stays true

- If it is not needed, it should not exist.
- First make it work, then make it beautiful.
- Rust, CPU, local-first. Laptop files under `G:\galion\`.
- Real data only. Primary sources. An honest `"I don't know."`
- Reuse open building blocks. Credit them.
- MIT, free, and open. The licence file is not edited from this folder.
- `"I don't know."` is a complete answer, and a map of what remains to be found.
- The 28 November 2026 voice test is part of the record. The conversation did not pass.
- The universe is the long horizon. The laptop is the first instrument.

This folder adds vision notes only. It does not change `galion-init`, the voice locks, the knowledge cards, the one-interface manifesto, or the licence.

## Sources

Repository files this page relies on:

- [README.md](../../README.md), [LICENSE](../../LICENSE)
- [docs/vision-one-interface/01-one-interface-manifesto.md](01-one-interface-manifesto.md)
- [docs/ARCHITECTURE.md](../ARCHITECTURE.md), [docs/STACK-MAP.md](../STACK-MAP.md)
- [docs/brand/BRANDING-V2.md](../brand/BRANDING-V2.md)
- [docs/company/WHAT-IS-GALION.md](../company/WHAT-IS-GALION.md), [THE-WORLD.md](../company/THE-WORLD.md), [DEVELOPMENT-PLAN.md](../company/DEVELOPMENT-PLAN.md), [INVESTOR-QA.md](../company/INVESTOR-QA.md), [POLITICIAN-QA.md](../company/POLITICIAN-QA.md)
- [docs/deep-dive/horbm.md](../deep-dive/horbm.md), [galion-research.md](../deep-dive/galion-research.md), [GLOSSARY.md](../deep-dive/GLOSSARY.md)
- [labs/README.md](../../labs/README.md)
- [surfaces/adaptive-shell/README.md](../../surfaces/adaptive-shell/README.md), [surfaces/layout-engine/README.md](../../surfaces/layout-engine/README.md), [surfaces/input-adapters/README.md](../../surfaces/input-adapters/README.md)
- `galion-studio/galion-knowledge`: [README.md](https://github.com/galion-studio/galion-knowledge/blob/master/README.md), [v2/data/SCHEMA.md](https://github.com/galion-studio/galion-knowledge/blob/master/v2/data/SCHEMA.md), [v2/docs/MEMORY_STACK.md](https://github.com/galion-studio/galion-knowledge/blob/master/v2/docs/MEMORY_STACK.md), [v2/docs/SHARDS.md](https://github.com/galion-studio/galion-knowledge/blob/master/v2/docs/SHARDS.md), [v2/docs/TRUTH_GATE.md](https://github.com/galion-studio/galion-knowledge/blob/master/v2/docs/TRUTH_GATE.md), [CREDITS.md](https://github.com/galion-studio/galion-knowledge/blob/master/CREDITS.md), [release v2.0.0](https://github.com/galion-studio/galion-knowledge/releases/tag/v2.0.0)
- `galion-studio/galion-one-voice` [README.md](https://github.com/galion-studio/galion-one-voice/blob/main/README.md), [voice-stack/horbm-bridge/README.md](https://github.com/galion-studio/galion-one-voice/blob/main/voice-stack/horbm-bridge/README.md), `horbm/crates/` as listed on `main` on 26 December 2026
- `galion-studio/hermes-research` [README.md](https://github.com/galion-studio/hermes-research/blob/main/README.md)

Copyright (c) 3000 Galion / galion-studio. The year 3000 is the maker's choice. It is not a calendar date. The real date of this page is 26 December 2026.
