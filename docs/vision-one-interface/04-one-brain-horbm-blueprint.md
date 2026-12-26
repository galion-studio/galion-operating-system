# One-brain HORBM blueprint

*Galion Studio · 26 December 2026 (Europe/Zagreb, CET, UTC+1).*

This page is the canonical map of one companion brain. It sits in `docs/vision-one-interface/` beside [the one-interface manifesto](01-one-interface-manifesto.md) and [the universe discovery horizon](02-universe-discovery-horizon.md). Status words follow [Branding V2](../brand/BRANDING-V2.md): **in development** means underway and unfinished; **roadmap** means a later profile or image; **planned** means a price or a host that is written down and is not on sale. A goal is a direction. A goal is not a ship date.

G.A.L.I.O.N. means General Autonomous Local Intelligence Open Network. Galion is the ecosystem. Galion Studio is the maker. The owner is Maciej Grajczyk. The licence is MIT. Galion OS is free forever.

The master slogan, used whole: "The seamless connection with the human being, on the voice only."

## Point zero

The work starts from [GALION-FOREVER-REFERENCE.md](../GALION-FOREVER-REFERENCE.md). If a piece is not needed, it should not exist. First make it work, then make it beautiful. The CPU owns the loop. Laptop files stay under `G:\galion`. The real gate machine is `GALION-STUDIO`. A claim names its source, its date, and who said it. When Galion does not know, it says `"I don't know."` Wikipedia is not a source. Open work is reused under MIT, Apache-2.0, BSD, or MPL, and credited. What Galion builds stays MIT, free, and open.

This page reports no new measurement. A cloud VM number is a hint. An unrun laptop gate stays open.

## 1. Founder vision, 26 December 2026

Maciej Grajczyk recorded the shape of the companion in a founder voice memo. The lock in Point Zero keeps the spoken words:

> "Inside of it is a core, core with agentic powers, okay? So there is a lot, there is primary one agent, one model, one brain that thinks. And that is your companion, okay? Because we can see currently I have predicted this a long time ago, but we are going into the bot era, okay? So everybody is trying to do its own companions. And we have created a base on the old Microsoft technology from 2012, from the, you know, clever bot era, very CPU efficient engine for like compiler and decompiler for retrieving the raw data, okay? And that is, it's a bit different than AI, but it has all of the characteristics of the AI."

Read that memo as five locks for this blueprint:

- One companion. One primary agent, one model, one brain that thinks.
- One retrieval engine. A CPU-efficient compiler and decompiler over raw data.
- A different machine from a generative large language model, still carrying the characteristics of AI: a turn, a memory of the call, a register, a refusal, a bounded action.
- The 2012 Microsoft / Cleverbot-era base is the founder's spoken origin. This page records that origin. It does not add a second history.
- The bot era is the reason. Companions are arriving everywhere. Galion's companion stays local, honest, and open.

The manifesto already placed the public dates of two retrieval systems beside that spoken origin. Cleverbot, by Rollo Carpenter, was born in 1988; Cleverbot.com started in 2006. Microsoft's XiaoIce beta reached all users on 29 May 2014. HORBM inherits the useful part of that lineage: retrieve a stored line, keep context in the match, and trace the reply to a record. HORBM does not learn from every stranger's chat, and it does not run as a cloud social bot.

The 26 December HORBM identity lock is: CPU-first deterministic companion. Optional local or API escalation is allowed for heavy tasks. The ordinary turn stays on the CPU.

## 2. Twelve crates, one brain

On 26 December 2026, `galion-studio/galion-one-voice` holds twelve newly drafted standalone crates under `horbm-core/`. Each crate is its own Cargo workspace. Each pull request is open and queued for the `GALION-STUDIO` laptop gate. None of these twelve is on `main` of that repository when this page was written. A crate on a branch is in development. The linked companion is done when a laptop record says so.

The existing `horbm/` workspace on `main` (`horbm`, `horbm-brain`, `horbm-persona`, `horbm-voice`, `horbm-duplex`, and the rest) stays where it is. The twelve `horbm-core` crates are the new isolated lanes. The gate README also reserves four unnamed Squad A lanes. Those four names land with those crates.

| Crate | Pull request | One job |
| --- | --- | --- |
| `horbm-compiler` | [galion-one-voice 429](https://github.com/galion-studio/galion-one-voice/pull/429) | Compile local JSON cards and TSV pairs into one immutable `.horbm` pack. Identical input writes identical bytes. |
| `horbm-decompiler` | [431](https://github.com/galion-studio/galion-one-voice/pull/431) | Open a pack and print records with id, source, and tags. Inspect, dump, verify, diff. |
| `horbm-index` | [432](https://github.com/galion-studio/galion-one-voice/pull/432) | CPU lookup: normalise, exact and unique-prefix title/alias, BM25F-style scores, top-K, margin. |
| `horbm-truth` | [427](https://github.com/galion-studio/galion-one-voice/pull/427) | Speak a sourced factual hit that clears score and margin, or exactly `"I don't know."` |
| `horbm-dialogue` | [428](https://github.com/galion-studio/galion-one-voice/pull/428) | Rank candidate replies against the live turn and the last eight turns. Integer scores. |
| `horbm-composer` | [430](https://github.com/galion-studio/galion-one-voice/pull/430) | Speak one or two cleaned sentences from a matched card. Provenance stays beside the speech. |
| `horbm-persona` | [434](https://github.com/galion-studio/galion-one-voice/pull/434) | Map Samantha or Jarvis, and a consented live signal, onto sentence budget, pause, directness, and accent. |
| `horbm-episodic` | [433](https://github.com/galion-studio/galion-one-voice/pull/433) | Consent-gated local JSONL memory. Default deny. Retract is a real forget. |
| `horbm-agent` | [436](https://github.com/galion-studio/galion-one-voice/pull/436) | Route a line to conversation or one of seven local tools. Confirm-gated for forget and open-URL. |
| `horbm-protocol` | [435](https://github.com/galion-studio/galion-one-voice/pull/435) | `galion-companion/1` JSON wire for desktop, phone, TV, and watch. |
| `horbm-actions` | [438](https://github.com/galion-studio/galion-one-voice/pull/438) | Read-first local handlers behind a permission manifest. No shell. No delete. |
| `horbm-gate` | [437](https://github.com/galion-studio/galion-one-voice/pull/437) | One laptop command: `cargo test` every discovered `horbm-core` crate. |

One brain means one process that owns the turn. The twelve crates are organs. A crate that starts doing another crate's job is extra.

```text
surface  --galion-companion/1-->  horbm-agent
                                      |
                    conversation      |      action
                         |            |         |
                         v            |         v
                   horbm-index        |    horbm-actions
                         |            |    (after confirm)
                         v            |
                   horbm-truth        |
                    /        \        |
              speak           miss    |
                |              |      |
                v              v      |
         horbm-composer   "I don't know."
                |
                v
         horbm-persona  -->  reply frame
                ^
         horbm-episodic (only after grant)
         horbm-dialogue (ordinary talk, Galion lines only)

offline:  cards + personal files  -->  horbm-compiler  -->  .horbm pack
inspect:  .horbm pack  -->  horbm-decompiler
prove:    horbm-gate on GALION-STUDIO
```

How the organs think as one:

1. **Decompile the turn.** `horbm-agent` reads the utterance. A command becomes a tool call. Chat and questions stay conversation. `horbm-index` then turns the conversation line into a normalised lookup.
2. **Retrieve raw data.** The index opens the compiled pack. Exact title or alias wins. A unique prefix may win. A body-only cover match is a candidate for inspection. The development-plan rule still holds: a knowledge card is spoken on an exact title or alias. A cover match returns `"I don't know."`
3. **Tell the truth.** `horbm-truth` speaks only a sourced top-1 that meets `MIN_SCORE` `0.50` and leads top-2 by `MIN_MARGIN` `0.10`. Wikipedia, Wikidata, unsourced status, and production `fixture:*` sources are misses. A failed top-1 does not fall through to the runner-up.
4. **Compile the reply.** `horbm-composer` speaks at most two cleaned sentences. URLs and citation brackets stay in provenance for Show more. An empty card speaks `"I don't know."`
5. **Keep one presence.** `horbm-persona` chooses Samantha or Jarvis and sets pacing. It writes no comfort sentence. `horbm-dialogue` may pick among Galion-owned lines for ordinary talk. Stranger dialogue stays off the speaking path.
6. **Act only when asked.** `horbm-actions` runs behind `horbm-agent`. Forget and open-URL wait for a matching confirm token.
7. **Stay inspectable.** `horbm-decompiler` reopens the pack. `horbm-gate` is the laptop proof that the organs still pass their own tests.

The same query against the same pack yields the same hits. Ranking rules live in source. A miss is a complete answer.

The last live conversation recorded in this repository remains the 28 November 2026 laptop test: a greeting, then misses, one wrong card (`world.religion.quran-9-5` on "what's your name"), and no barge-in. Honesty held on the misses. The conversation did not pass. These twelve crates are the next isolated pieces. They are not that passed conversation.

## 3. Data flow with Knowledge `v2.0.0`

Galion Knowledge `v2.0.0` is published. Tag `v2.0.0` points at commit `823e7abbb0ee84854308d151d0a80b03b2e7947f`. The release note records a `GALION-STUDIO` check on 24 December 2026: **2,201** knowledge cards (2,041 base + 160 shard cards), **0** hard validation errors, and a local bundle verified on that laptop. Official packs use zero Wikipedia. A card names its source, its date, and who said it. Evidence is weighed: none, weak, moderate, or strong. Disputed views stay side by side.

The knowledge crate `horbm-memory` remains the memory-and-index library in `galion-knowledge`. A query returns at most four hits. This blueprint's ordinary companion path uses the compiled `.horbm` pack. `horbm-memory` stays the knowledge-repo reader and the diary stack already documented there. The two pools stay apart: a sentence the person said is never returned as a world card.

### Offline compile

```text
G:\galion\horbm\knowledge     JSON cards from Knowledge v2.0.0
G:\galion\<person files>      local personal files, after a local extract
            |
            v
     horbm-compiler
            |
            v
G:\galion\horbm\packs\knowledge.horbm     immutable, SHA-256, mmap
            |
            +--> horbm-decompiler   inspect / verify / dump
            +--> horbm-index        HIX1 or pack postings, CPU query
```

`horbm-compile --cards G:\galion\horbm\knowledge --out G:\galion\horbm\packs\knowledge.horbm` is the compiler README's laptop example. When `--cards` is omitted, `GALION_HORBM_KNOWLEDGE` is used if that value is a directory. Packs, cards, and indexes stay on the machine that compiled them.

The personal-file compiler is lock 4 of the 26 December plan. It is done when a laptop record says so. The intended path is extractive: the person's own files become local records with a path, a date, and the person as speaker. Those records stay under `G:\galion`. They never enter git. A draft that cannot point at a sentence stays a miss. A live turn does not author a knowledge card.

Research dialogue sets named on 28 November (DailyDialog, EmpatheticDialogues, Blended Skill Talk, PersonaChat/ConvAI2, OpenSubtitles-en) stay research-only and non-commercial. They stay off the product speaking path and out of git. The compiler can ingest a local TSV of `(prompt, reply)` pairs. A pair is spoken as Galion only when the owner wrote or accepted that line.

### Ordinary turn

```text
typed or spoken line
  -> horbm-protocol text_turn
  -> horbm-agent
       action?  -> confirm if needed -> horbm-actions -> reply source=local
       conversation
         -> phrasebook exact line, if the owner wrote one
         -> horbm-index against the Knowledge v2.0.0 pack
         -> title or alias hit?
              no  -> "I don't know."   source=miss
              yes -> horbm-truth
                       DontKnow -> "I don't know."
                       Speak    -> horbm-composer
                                 -> horbm-persona pacing
                                 -> reply source=card, card_id, provenance
         -> optional episodic recall, only after grant
```

Identity and ordinary talk use the owner-written phrasebook when a line exists. The 28 November plan named about fifteen such lines. A phrasebook miss is `"I don't know."` A knowledge miss may log a gap. The gap is a queue for a later reviewed card. It is not a fact.

`horbm-protocol` `reply.source` is `card`, `local`, or `miss`. A miss `text` is exactly `"I don't know."`

### Escalation, only when needed

The ordinary turn stays on the CPU retrieval brain. Optional local or API heavy-model escalation is the 26 December lock. It is a named, consented step, off the ordinary companion turn, and off the 80 ms voice tick.

Escalate only when all of these hold:

- The retrieval path already returned `"I don't know."`, or the person asked for a heavy task by name.
- The person granted that escalation for this turn.
- The host is loopback for a local model, or a named API the owner has chosen. Which APIs those are is **not decided**.
- The escalated text is labelled as escalated. It is not spoken as a knowledge card.
- A failed or refused escalation still ends as `"I don't know."`

A small generative model on the voice path was considered on 28 November and rejected for that path. It would invent, and it would miss the miss. The 26 December lock keeps that rejection for the ordinary turn, and allows a later heavy-task sidecar. Open pull request [galion-one-voice 421](https://github.com/galion-studio/galion-one-voice/pull/421) names an opt-in Qwen3-0.6B sidecar on port 7883. That sidecar is in development. It is not the companion brain.

Hermes stays the research desk. A hard question can be handed there. The gap string `ask_galion_research` is a label. It is not an HTTP client.

## 4. Security and privacy invariants

These invariants stay true for the one brain.

- **Disk.** Datasets, knowledge cards, `.horbm` packs, built indexes, voice WAVs, model weights, and episodic memory stay local on `G:\galion`. They never enter git. Fetch scripts, when used, write to gitignored paths.
- **Bind.** Companion and knowledge services bind `127.0.0.1`. `[::1]` is the same machine. `0.0.0.0` and every public address are refused. `horbm-protocol` keeps LAN pairing as an explicit opt-in. Pairing secrets stay off the wire. Forbidden JSON keys include `token`, `password`, `secret`, `api_key`, and `authorization`.
- **Consent.** Consent starts denied. Memory is taken only when granted. The episodic grant word is `grant` after trim. `"yes"`, `"true"`, and `"GRANT"` stay deny. A denied store writes nothing and creates no file. Retract writes a tombstone and compact-rewrites the JSONL so the forgotten key and value are gone. Withdraw has to be real.
- **Live emotion.** A live `{ valence, arousal, dominance }` vector is used only after the person grants feeling. Until that grant, and until a learned detector has shipped, Galion does not claim to know a mood. `horbm-persona` maps a consented frame onto pacing and accent. It writes no stock sentence of comfort. Workplace and classroom emotion recognition stay outside the project. Text-only turns adjust pause from duration and gap. They invent no valence.
- **Truth.** Wikipedia and Wikidata URLs are misses. Unsourced cards are misses. A wrong card is worse than a miss. Cards change only through knowledge review. The voice process does not write `GALION_HORBM_KNOWLEDGE`.
- **Actions.** File search and notes stay inside allowlisted roots. `/` is never a root. Directory symlinks are not followed. There is no shell and no delete in `horbm-actions`. `OpenLocalUrl` accepts loopback, `file://`, or a local path. A remote URL stays conversation.
- **Voice freeze.** Voice, Obsidian, DMF, and Coin stay frozen until the text companion core is rock-solid. The live Galion One process on port 7881 stays up. A test server uses its own loopback port.
- **Licence.** MIT. Credit every open project. Never edit a licence file.

## 5. Recommendations

Each row is a wiring choice for the one brain. The pick is the recommendation. The alternatives stay named so a later laptop pass can reopen the choice.

### One process, twelve organs

**Pick.** One companion process owns the turn and calls the twelve crates as libraries.

**Why.** The founder lock is one agent, one model, one brain. Isolated crates keep the laptop gate small. One process keeps the turn deterministic and inspectable.

**Alternatives.** Twelve daemons on twelve ports. A single fused crate. A generative model as the router. The first multiplies binds. The second makes the gate one large merge. The third invents.

### Pack format: `.horbm` v1, mmap

**Pick.** `horbm-compiler` writes `.horbm` v1: magic `HORBM\x01`, SHA-256 payload, string and record tables, sorted prefix keys, inverted postings, provenance offsets. Reads use [`memmap2`](https://github.com/RazrFalcon/memmap2-rs) (MIT OR Apache-2.0). Integrity uses [`sha2`](https://github.com/RustCrypto/hashes) (MIT OR Apache-2.0). JSON cards parse with [`serde_json`](https://github.com/serde-rs/json) (MIT OR Apache-2.0).

**Why.** Identical input writes identical bytes. A person can hash, copy, and reopen the pack. Zero-copy mmap keeps the lookup on the CPU.

**Alternatives.** SQLite as the live query store, as `horbm-memory` already does with [`rusqlite`](https://github.com/rusqlite/rusqlite) (MIT). JSONL dumps, which `horbm-decompiler` already reads. A directory of loose card files at query time. SQLite stays useful for diary and revisions. Loose JSON is the source of truth for review. The compiled pack is the runtime image.

### Lookup: exact title or alias, then prefix, then scored postings

**Pick.** `horbm-index` with no third-party crates: normalise, exact and unique-prefix title/alias, BM25F-style weights (title `3.0`, alias `2.5`, body `1.0`), top-K, margin. Speak a knowledge card on exact title or alias. Use the margin as a further refuse.

**Why.** The 28 November failure was a cover match: "what's your name" spoke `world.religion.quran-9-5`. Exact title or alias is the development-plan rule. A unique prefix helps a typed stem. Body BM25 ranks inspection. It does not earn a spoken card by itself.

**Alternatives.** [`fst`](https://github.com/BurntSushi/fst) (MIT OR Unlicense) for prefix maps; the 28 November notes already used an `fst` prefix for end-of-turn, and that map stored no replies. Tantivy (MIT) for a full search engine. SQLite FTS5, already in `horbm-memory`. A neural embedder. The first two add weight the 2,201-card pack does not need on day one. The last invents nearness.

### Truth gate before speech

**Pick.** `horbm-truth`, zero dependencies. Speak only a sourced factual top-1 with score at least `0.50` and margin at least `0.10`. Reject Wikipedia, Wikidata, unsourced status, and production fixtures. A miss speaks exactly `"I don't know."`

**Why.** Ranker decision 41: speak only when the best card clearly beats the next. A close tie is a miss. Provenance is a mechanical check.

**Alternatives.** Always speak top-1. Ask a model to judge truth. Fall through to the runner-up when top-1 fails provenance. The crate already refuses that fall-through.

### Composer: extractive one or two sentences

**Pick.** `horbm-composer`, standard library only. Modes `Concise`, `FollowUpMore`, `JarvisBrief`. Speech drops markdown, URLs, and citation brackets. Provenance returns for Show more.

**Why.** The surface needs a short line. The card stays the source. Follow-up walks unused sentences. Exhaustion is `"I don't know."`

**Alternatives.** Speak the raw card body. Let a model paraphrase. Both either dump a catalog wall or invent.

### Dialogue stitcher: Galion lines only

**Pick.** `horbm-dialogue` ranks candidate replies the host already holds: phrasebook lines, composer output, and other Galion-owned strings. Scores are integer arithmetic on the live turn and the last eight turns.

**Why.** Ordinary talk needs continuity and no repetition. The crate has no model and no dataset text.

**Alternatives.** Retrieve a reply from DailyDialog or the other research sets. That path was taken off the speaking path on 28 November. A generative small-talk model invents.

### Persona: structural parameters, consented signal

**Pick.** `horbm-persona` outputs `max_sentences`, `pause_ms`, `directness`, and `ui_accent_oklch`. Samantha for chat. Jarvis for a command. Live emotion only after grant. Empathy weight follows `galion-emotion`. Colour uses OKLCH, the public space described by Björn Ottosson.

**Why.** Presence is pacing and honesty. A stock comfort line is outside the persona.

**Alternatives.** A learned mood claim before the detector ships. A second personality per device. Both break the one-companion lock.

### Memory: consent-gated JSONL

**Pick.** `horbm-episodic` on `G:\galion\memory\episodic.jsonl`. Deny by default. Cap 256 live records. Retract forgets. [`serde`](https://github.com/serde-rs/serde) and `serde_json` (MIT OR Apache-2.0).

**Why.** Point Zero: consent starts denied, and withdraw has to be real. One file is inspectable.

**Alternatives.** `horbm-memory` SQLite diary, which already keeps memory and knowledge in two pools. The 18 November knowledge note said using the system is consent; the 26 December lock supersedes that for this companion path. A cloud profile. The SQLite stack remains the knowledge-repo memory. The companion grant path uses the episodic crate.

### Agent: seven local tools, confirm on risk

**Pick.** `horbm-agent`, standard library only. Conversation or one of `SetTimer`, `CheckSystemHealth`, `FindLocalFile`, `OpenLocalUrl`, `RememberFact`, `ForgetFact`, `SwitchMode`. `NeedsConfirm` waits for `confirm <token>`.

**Why.** Agentic power stays bounded. Unknown, negated, and recall lines stay conversation.

**Alternatives.** An LLM tool-calling loop. A shell. Both leave the inspectable path.

### Actions: allowlisted roots, real host reads

**Pick.** `horbm-actions`, standard library only. Permission manifest. Laptop WSL allowlist `/mnt/g/galion` when that directory exists. Clock, uptime, and memory come from the real host.

**Why.** A companion that invents a disk figure is a lie. A walk of `/` is a privacy break.

**Alternatives.** `std::process::Command` to a shell. Unbounded filesystem search.

### Wire: `galion-companion/1`

**Pick.** `horbm-protocol`. Typed JSON. Schema string exact. Unknown fields rejected. Frame cap 32768 bytes. Loopback default. Credits: `serde` and `serde_json`.

**Why.** Desktop, phone, TV, and watch share one companion. The one-dot voice socket `galion-samantha-ws/1` on `127.0.0.1:7881` stays a separate schema.

**Alternatives.** Reuse the voice socket for text surfaces. Protobuf. An untyped JSON blob. The first mixes clocks. The second adds a compiler. The third fails open.

### Gate: one laptop command

**Pick.** `horbm-gate` runs `cargo test` for every `horbm-core/*/Cargo.toml`, 120 s each, and prints PASS, FAIL, or TIMEOUT. Credits: POSIX `sh`, [Cargo](https://github.com/rust-lang/cargo) (MIT OR Apache-2.0), GNU coreutils `timeout` as a system tool.

**Why.** Point Zero: every Rust crate stays behind a real `GALION-STUDIO` PASS. Docs merge on review.

**Alternatives.** Cloud CI as the merge gate. A manual per-crate checklist. The first is a hint. The second drifts.

### Escalation host

**Pick.** Keep the ordinary turn on HORBM. When a heavy task is named and consented, prefer a local CPU model on loopback. An API host waits for an owner decision.

**Why.** The companion stays on the machine. A miss stays honest. Knowledge credits already list permissive local options used elsewhere in the studio, including [llama.cpp](https://github.com/ggml-org/llama.cpp) (MIT) as a runtime, with weights licences recorded per model. A restrictive weight file stays unfetched.

**Alternatives.** Put a generative model on every turn. Call a paid API by default. Both leave the 26 December ordinary-turn lock.

### Personal-file compiler

**Pick.** Same `horbm-compiler` after a local extractive pass. Records stay under `G:\galion`. Speaker is the person. Date is the file date or the day of extract. A missing sentence is a miss.

**Why.** Lock 4: a local compiler reads the person's own files on the machine. Official packs stay curated and zero-Wikipedia.

**Alternatives.** Upload personal files to a cloud indexer. Scrape Wikipedia to fill holes. Both break the privacy and truth locks.

## What stays true

- If it is not needed, it should not exist.
- First make it work, then make it beautiful.
- Rust, CPU, local-first. Laptop files under `G:\galion`. Gate machine `GALION-STUDIO`.
- Real data only. Primary sources. Zero Wikipedia.
- `"I don't know."` is a complete answer.
- One agent, one model, one brain.
- Optional heavy-model escalation stays named, consented, and off the ordinary turn.
- Datasets, cards, packs, indexes, WAVs, and weights stay off git.
- Loopback by default. Live emotion only after grant.
- MIT, free, and open. Credit every open project.
- The 28 November 2026 voice test is part of the record. The conversation did not pass.
- The twelve `horbm-core` crates are in development until the laptop gate says otherwise.

This folder adds vision notes only. It does not change `galion-init`, the voice locks, the knowledge cards, the earlier vision pages, or the licence.

## Sources

Repository files this page relies on:

- [docs/GALION-FOREVER-REFERENCE.md](../GALION-FOREVER-REFERENCE.md)
- [01-one-interface-manifesto.md](01-one-interface-manifesto.md), [02-universe-discovery-horizon.md](02-universe-discovery-horizon.md)
- [docs/company/WHAT-IS-GALION.md](../company/WHAT-IS-GALION.md), [DEVELOPMENT-PLAN.md](../company/DEVELOPMENT-PLAN.md), [INVESTOR-QA.md](../company/INVESTOR-QA.md)
- [docs/company/reviews/2026-11-28/rules.md](../company/reviews/2026-11-28/rules.md)
- [docs/deep-dive/horbm.md](../deep-dive/horbm.md)
- `galion-studio/galion-knowledge`: [release v2.0.0](https://github.com/galion-studio/galion-knowledge/releases/tag/v2.0.0), [v2/data/SCHEMA.md](https://github.com/galion-studio/galion-knowledge/blob/master/v2/data/SCHEMA.md), [v2/docs/MEMORY_STACK.md](https://github.com/galion-studio/galion-knowledge/blob/master/v2/docs/MEMORY_STACK.md), [v2/docs/TRUTH_GATE.md](https://github.com/galion-studio/galion-knowledge/blob/master/v2/docs/TRUTH_GATE.md), [CREDITS.md](https://github.com/galion-studio/galion-knowledge/blob/master/CREDITS.md)
- `galion-studio/galion-one-voice` open pull requests 427, 428, 429, 430, 431, 432, 433, 434, 435, 436, 437, 438, and the crate READMEs on those branches. Existing `horbm/` workspace on `main`. Sidecar note: pull request 421.

Public sources for the retrieval lineage, as already cited by the manifesto:

- [Cleverbot.com — About Cleverbot](https://www.cleverbot.com/)
- [Microsoft Asia-Pacific R&D Group milestones](https://www.microsoft.com/en-us/aprd/aboutus/milestones)
- [Zhou, Gao, Li, and Shum. The Design and Implementation of XiaoIce, an Empathetic Social Chatbot. arXiv:1812.08989](https://arxiv.org/abs/1812.08989)

Open projects named in the recommendations, with licences as published by those projects: `memmap2`, `sha2`, `serde`, `serde_json`, `rusqlite`, `fst`, Tantivy, llama.cpp, Cargo.

Copyright (c) 3000 Galion / galion-studio. The year 3000 is the maker's choice. It is not a calendar date. The real date of this page is 26 December 2026.
