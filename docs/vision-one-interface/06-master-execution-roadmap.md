# Master execution roadmap

*Galion Studio · 26 December 2026 (Europe/Zagreb, CET, UTC+1).*

This page is the canonical execution sequence from Point Zero. It sits in `docs/vision-one-interface/` beside [the one-interface manifesto](01-one-interface-manifesto.md) and [the universe discovery horizon](02-universe-discovery-horizon.md). Status words follow [Branding V2](../brand/BRANDING-V2.md): **in development** means underway and unfinished; **roadmap** means a later profile or image; **planned** means a price or a host that is written down and is not on sale. A goal is a direction. A goal is not a ship date.

G.A.L.I.O.N. means General Autonomous Local Intelligence Open Network. Galion is the ecosystem. Galion Studio is the maker. The owner is Maciej Grajczyk. The licence is MIT. Galion OS is free forever.

The master slogan, used whole: "The seamless connection with the human being, on the voice only."

A claim on this page is one of three kinds. A **lock** is a founder decision of 26 December 2026. A **record** is a fact already written in a Galion repository, a GitHub release, or a signed company note. A **horizon** is a direction. A horizon is a fact only when a repository file or a laptop measurement records it.

## Point zero

The work starts from [GALION-FOREVER-REFERENCE.md](../GALION-FOREVER-REFERENCE.md). If a piece is not needed, it should not exist. First make it work, then make it beautiful. The CPU owns the loop. The person's machine holds the work. Laptop files stay under `G:\galion`. The real gate machine is `GALION-STUDIO`. A claim names its source, its date, and who said it. When Galion does not know, it says `"I don't know."` Open work is reused under MIT, Apache-2.0, BSD, or MPL, and credited. What Galion builds stays MIT, free, and open.

This page reports no new measurement. A cloud VM number is a hint. An unrun gate stays open. Say **not measured** when a number was not measured.

The locked 6-Point CEO Foundation Plan is the sequence:

1. Ship Galion Knowledge `v2.0.0` publicly first, then HORBM next.
2. First screen wedge: zero-install local Web/PWA `--u` adaptive surface.
3. HORBM identity: CPU-first deterministic companion.
4. Data and MIT. Official packs use zero Wikipedia.
5. 30-day non-negotiable deliverable: one working HORBM text companion window on `GALION-STUDIO`.
6. Tiered merge gate: docs and HTML on review; every Rust crate behind a real laptop PASS.

Voice, Obsidian Open Mind, Galion Deep Mr Fake, and Galion Coin stay frozen until that core is rock-solid.

## 1. Current verified baseline, 26 December 2026

This section is a snapshot. Later work updates the repositories. This page stays the execution index.

### Knowledge `v2.0.0`

**Record.** The GitHub release [Galion Knowledge v2.0.0](https://github.com/galion-studio/galion-knowledge/releases/tag/v2.0.0) is published. Tag `v2.0.0` points at commit `823e7abbb0ee84854308d151d0a80b03b2e7947f`. The release was created on 24 December 2026 and published on 26 December 2026 at 18:50 UTC. The release note records a `GALION-STUDIO` check on 24 December 2026: 2,201 knowledge cards (2,041 base + 160 shard cards), 0 hard validation errors, and a local bundle verified on that laptop (`galion-knowledge-v2.0.0.tar.gz` 13,083,296 bytes, `galion-knowledge-v2.0.0.zip` 17,415,841 bytes, `SHA256SUMS` OK, `start-windows.bat` included). The same note says the prebuilt archives from `G:\galion` upload on the next laptop sync. When this page was written, the GitHub release asset list was empty. Source for the tag is on GitHub. The attached archives wait on that laptop sync.

HORBM after that release is the next lock. It is shipped when a laptop record says so.

### Seven foundation and surface pull requests on `galion-operating-system`

**Record.** Pull requests `#98` through `#104` are merged on `main` of `galion-studio/galion-operating-system`.

| PR | Merged (UTC) | What landed | What it is not |
|---|---|---|---|
| [#98](https://github.com/galion-studio/galion-operating-system/pull/98) | 26 Dec 2026 18:50 | `surfaces/adaptive-shell/`: offline `--u` preview, forms `desk`, `hand`, `room`, `glance` | A live companion. Replies are labelled demo state. |
| [#99](https://github.com/galion-studio/galion-operating-system/pull/99) | 26 Dec 2026 18:50 | `docs/vision-one-interface/01-one-interface-manifesto.md` | An implementation of `--u` by itself. The later surface folders hold the preview. |
| [#100](https://github.com/galion-studio/galion-operating-system/pull/100) | 26 Dec 2026 18:51 | `surfaces/layout-engine/`: modes `ambient`, `chat`, `card`, `action` | A linked HORBM brain. Demo data is labelled. A miss in chat is `I don't know.` |
| [#101](https://github.com/galion-studio/galion-operating-system/pull/101) | 26 Dec 2026 18:51 | `surfaces/input-adapters/`: desktop, TV, watch, and touch intents | A shipped image profile. Marked in development. |
| [#102](https://github.com/galion-studio/galion-operating-system/pull/102) | 26 Dec 2026 18:53 | `docs/GALION-FOREVER-REFERENCE.md` | A substitute for the laptop gate. |
| [#103](https://github.com/galion-studio/galion-operating-system/pull/103) | 26 Dec 2026 18:53 | `docs/vision-one-interface/02-universe-discovery-horizon.md` | A claim that Galion already explores the cosmos. |
| [#104](https://github.com/galion-studio/galion-operating-system/pull/104) | 26 Dec 2026 18:54 | `surfaces/vision-archive/`: local founder vision audio archive and CPU transcript helper | Committed WAV or M4A files. Private recordings stay on the laptop. |

A LAN bind, a PWA install path, and a live companion reply remain the rest of lock 2. They are done when a laptop record says so.

### Sixteen Rust pull requests queued on `galion-one-voice`

**Record.** Pull requests `#423` through `#438` on `galion-studio/galion-one-voice` are open. None of them is merged. None of them has a `GALION-STUDIO` PASS recorded on this page. A crate on a branch is not a passed gate.

| PR | Tree | Piece |
|---|---|---|
| [#423](https://github.com/galion-studio/galion-one-voice/pull/423) | `voice-stack/` | Text-only HORBM chat window on `127.0.0.1:7884` |
| [#424](https://github.com/galion-studio/galion-one-voice/pull/424) | `voice-stack/horbm-session` | Multi-turn memory and follow-up routing |
| [#425](https://github.com/galion-studio/galion-one-voice/pull/425) | `voice-stack/horbm-convo` | Dialogue retrieval over the local reply FST pack |
| [#426](https://github.com/galion-studio/galion-one-voice/pull/426) | `scripts/`, `tools/` | Local dialogue-pack cleaner and one-click 7884 chat launcher |
| [#427](https://github.com/galion-studio/galion-one-voice/pull/427) | `horbm-core/horbm-truth` | Truth and provenance gate |
| [#428](https://github.com/galion-studio/galion-one-voice/pull/428) | `horbm-core/horbm-dialogue` | CPU turn stitcher |
| [#429](https://github.com/galion-studio/galion-one-voice/pull/429) | `horbm-core/horbm-compiler` | Deterministic `.horbm` pack compiler |
| [#430](https://github.com/galion-studio/galion-one-voice/pull/430) | `horbm-core/horbm-composer` | Deterministic card replies |
| [#431](https://github.com/galion-studio/galion-one-voice/pull/431) | `horbm-core/horbm-decompiler` | Pack decompiler and inspector |
| [#432](https://github.com/galion-studio/galion-one-voice/pull/432) | `horbm-core/horbm-index` | CPU query crate |
| [#433](https://github.com/galion-studio/galion-one-voice/pull/433) | `horbm-core/horbm-episodic` | Local JSONL memory store |
| [#434](https://github.com/galion-studio/galion-one-voice/pull/434) | `horbm-core/horbm-persona` | Emotion and persona signal bridge |
| [#435](https://github.com/galion-studio/galion-one-voice/pull/435) | `horbm-core/horbm-protocol` | `galion-companion/1` cross-device wire protocol |
| [#436](https://github.com/galion-studio/galion-one-voice/pull/436) | `horbm-core/horbm-agent` | Deterministic one-brain tool router |
| [#437](https://github.com/galion-studio/galion-one-voice/pull/437) | `horbm-core/horbm-gate` | Laptop gate harness (`run-horbm-core-gate.sh`) |
| [#438](https://github.com/galion-studio/galion-one-voice/pull/438) | `horbm-core/horbm-actions` | Safe local OS action handlers |

The last live conversation recorded in this repository remains the 28 November 2026 laptop test. The review called what a person heard a card reader with a microphone. Honesty held on the misses. The conversation did not pass. `"what's your name"` spoke the wrong card `world.religion.quran-9-5`. That record stays.

The 30-day companion window is open until `GALION-STUDIO` shows the window, the adaptive surface, and the V2 cards answering together, with `"I don't know."` on a miss.

## 2. Execution sequence

A phase is done when a file in a Galion repository, or a laptop measurement, records it as done. Days below are the locked windows from 26 December 2026. They are a work order. They are not a published ship date.

```text
Phase 1  Days 1-7    Knowledge assets + horbm-core laptop gate, one PR at a time
Phase 2  Days 8-30   --u shell wired to live HORBM text + Knowledge V2 cards
Phase 3  unfreeze    Voice, Open Mind, Deep Mr Fake, Coin, each on its own gate
Phase 4  horizon     MIT foundation + verified local graph -> discovery horizon
```

### Phase 1 — Immediate, Days 1–7

**Status:** in development. The release and the queued pull requests exist. The laptop work has not been recorded as done.

Work stays on `GALION-STUDIO`, files under `G:\galion`. The live service on port `7881` stays up. A test server uses its own loopback port.

1. **Upload Knowledge `v2.0.0` assets from `G:\galion`.** Attach `galion-knowledge-v2.0.0.tar.gz`, `galion-knowledge-v2.0.0.zip`, and `SHA256SUMS` to the published GitHub release. Confirm the byte counts in the release note. Confirm `SHA256SUMS` OK. A stranger who needs the archive still depends on this sync, or on building from the tagged source.
2. **Run the `horbm-core/` laptop `cargo test` gate, one pull request at a time.** Check out one of `#427`–`#438`. From that crate directory, run `cargo test`. Record PASS or FAIL, the crate name, the commit, and the machine name `GALION-STUDIO`. Merge only a verified PASS. A FAIL stays open. After `#437` has itself passed a laptop run of `sh horbm-core/horbm-gate/run-horbm-core-gate.sh`, later crate checks may use that harness. The harness is a helper. The PASS is still the laptop.
3. **Keep `#423`–`#426` behind the same Rust gate.** Those four pull requests are the text companion path on port `7884`. They merge only after their own laptop smoke: `scripts/horbm-chat-smoke.sh` for `#423`, then the session, convo, and launcher checks named in each pull request. Port `7881` stays untouched.

Phase 1 is done when the Knowledge archives are attached, every `horbm-core/` pull request that will be used has a recorded laptop PASS or a recorded FAIL left open, and no Rust crate has been merged on a cloud hint.

Suggested crate order, after the harness itself: truth, index, compiler, decompiler, composer, dialogue, episodic, persona, protocol, agent, actions. The order is a convenience. Each crate still stands or falls on its own PASS.

### Phase 2 — 30-day non-negotiable deliverable, Days 8–30

**Status:** in development. The adaptive-shell preview and the Knowledge `v2.0.0` release exist. The working window is the deliverable.

**Lock.** One working HORBM text companion window on `GALION-STUDIO`, backed by the adaptive surface and Knowledge V2 cards.

Wire the merged `--u` Web/PWA adaptive shell to the live HORBM text companion and to Knowledge V2 cards on `GALION-STUDIO`. Bind `127.0.0.1` and the LAN. Verify the feel on a desktop, a phone, and a TV. Watch remains a later `--u` class.

The window is done only when all of the following are true on the laptop:

- A person opens the `--u` surface from `127.0.0.1` and from a LAN address on the same machine.
- A typed turn reaches the live HORBM text companion. Demo-state replies are gone from that path.
- A sourced hit shows the claim, and keeps source, date, and speaker behind **Show more**.
- A miss is exactly `"I don't know."`
- `"what's your name"` does not speak `world.religion.quran-9-5`.
- Desktop (`desk`), phone (`hand`), and TV (`room`) each keep one window, one prompt, and readable type from `--u`.
- Knowledge V2 cards used in that window come from the published pack, including the uploaded archives once Phase 1 has attached them.

Voice remains the master connection. Text comes first because a typed turn can be inspected, repeated, and compared with the card file. A shell with demo replies leaves this gate open.

### Phase 3 — Explicit unfreeze gates

**Status:** frozen. Voice, Obsidian Open Mind, Galion Deep Mr Fake, and Galion Coin stay frozen until the Phase 2 core is rock-solid. Each unfreeze is its own owner decision, recorded on the laptop.

#### Voice (Vosk / Piper / Chatterbox)

Unfreeze Voice only after Phase 2 is recorded as done, and after a later laptop run meets the 28 November 2026 duplex pass bar already written in Point Zero:

- real-time factor under 1, target under 0.3
- p95 under 80 ms per 80 ms chunk
- first audio under 200 ms
- response gap p50 under 300 ms
- barge-in stop at or under 160 ms
- a miss exactly `"I don't know."`

Those clocks are laptop clocks. This page reports no new measurement. The test server binds `127.0.0.1:7882`. The live `7881` service stays up. English recognition stays Vosk (Apache-2.0). The mouth stays Piper (trainer MIT) with the LJ Speech voice (public domain), and the fetch script keeps deleting the GPL espeak-ng data. Chatterbox (MIT, Resemble AI) stays the clone path named in the voice README. Weights stay out of git. A card is spoken only on an exact title or alias. The nine-step path in [DEVELOPMENT-PLAN.md](../company/DEVELOPMENT-PLAN.md) remains the voice work order after the freeze lifts.

#### Obsidian Open Mind desktop

Unfreeze the Open Mind desktop only after Phase 2 is recorded as done. The desktop then hosts the same companion, the same Knowledge V2 cards, and the same `"I don't know."` miss. It does not grow a second knowledge store or a second personality. `galion-studio/obsidian-open-mind` is the desktop layer. It is a different project from the Obsidian note-taking app. Proof is a laptop run that opens the real loopback programs named on the first-start screen.

#### Galion Deep Mr Fake

Unfreeze Deep Mr Fake only after Phase 2 is recorded as done, and after the owner records a separate laptop gate for that tree. [INVESTOR-QA.md](../company/INVESTOR-QA.md) keeps a GPU for this line, separate from the CPU voice path. A public repository named `Galion-Deep-Mr-Fake-v2` is named in that note. What a later tree contains is **not documented** in the files this page read. This page invents none of it.

#### Galion Coin

Unfreeze Coin only after Phase 2 is recorded as done, and after the owner writes a Coin product description and a laptop record. Coin is named in the 26 December lock. A Coin product description was **not found** in `galion-operating-system` when Point Zero was written. Money stays denied on the voice profile notes. Billing stays off. `paid_tiers` stays false.

### Phase 4 — Long horizon

**Status:** goal.

Connect the open MIT foundation and a verified local knowledge graph to the Universe Discovery Horizon in [02-universe-discovery-horizon.md](02-universe-discovery-horizon.md).

The path already written there stays the path:

1. Knowledge `v2.0.0`, a HORBM text companion, and one adaptive interface. Phase 2 of this roadmap is that first instrument.
2. Personal and lab-scale `.horbm` primary-source packs for physics, biology, astronomy, mathematics, and engineering. `.horbm` stays a design name until a file implements it. `#429` and `#431` are candidate compiler and decompiler crates. They become real when a laptop PASS and a laptop compile record say so.
3. Open MIT federated discovery nodes that flag contradictions and map what is still unknown.

Discovery begins at the boundary between a sourced claim and a hole. Every honest miss is a map pin. A generated card still waits for review and the truth gate. Wikipedia stays rejected. The universe is the long horizon. The laptop is the first instrument.

## 3. Tiered merge and testing discipline

**Lock 6.** Docs and HTML surfaces merge on review. Every Rust crate stays behind a real `GALION-STUDIO` laptop gate PASS.

| Kind of change | Merge rule | Test rule |
|---|---|---|
| Docs, including this folder | Review, then merge | No laptop crate gate. Claims still name a source. |
| HTML / CSS / JS surfaces | Review, then merge | Owner opens the page locally. Cloud VM does not run the check. |
| Rust crates | Merge only after a recorded `GALION-STUDIO` PASS | `cargo test` on the laptop, one pull request at a time. A green cloud check is a hint. |
| Knowledge cards | Knowledge review only | A source, a date, a speaker, the schema, and the truth gate. The voice process does not write `GALION_HORBM_KNOWLEDGE`. |

Cloud agents write and open a pull request. They do not run tests or benchmarks on a cloud VM. GitHub is for merging. An unrun gate stays open.

**Post-Ultra sustainability.** After the current cloud-agent window, coding work continues on `GALION-STUDIO` with a local open-source harness and the laptop GPU, files under `G:\galion`. The companion path stays on the CPU. The GPU is for local coding assist and for the later Deep Mr Fake line. It is not the premise of HORBM. Plus and Ultra stay planned prices. Billing is not live.

The local harness pick is [Aider](https://github.com/Aider-AI/aider) (Apache-2.0) driving a local model served by [llama.cpp](https://github.com/ggml-org/llama.cpp) (MIT). Knowledge `CREDITS.md` already names llama.cpp. Weights stay on `G:` and out of git. A model ships into that harness only when both the code licence and the weights licence are MIT, Apache, BSD, or MPL.

## 4. Recommendations

Each pick below is a recommendation for the owner. The steward remains Maciej Grajczyk. He merges.

### Sequencing

**Pick.** Knowledge asset upload first, then `horbm-core/` laptop `cargo test` one pull request at a time, then the text companion on `7884`, then the `--u` wiring.

**Why.** Lock 1 ships Knowledge publicly first. Lock 6 keeps every Rust crate behind a laptop PASS. One pull request at a time keeps a FAIL attributable to one crate. Text before voice keeps the 28 November failure from repeating: a surface, and nothing honest to say.

**Alternatives.** Merge the sixteen pull requests as a batch after one combined run. That hides which crate failed. Unfreeze Voice first and finish the 28 November duplex bar before the text window. That repeats the recorded miss: spoken turns that ordinary talk could not hold. Wire the `--u` shell to demo replies and call the 30-day deliverable done. A demo reply is labelled demo state. It is not a live companion.

### Unfreeze

**Pick.** Keep Voice, Open Mind, Deep Mr Fake, and Coin frozen until Phase 2 is recorded as done. Then unfreeze each line on its own written gate.

**Why.** Lock 5 freezes those four until the text core is rock-solid. Separate gates keep a desktop mock-up, a clone demo, or a Coin sketch from closing a conversation that has not yet answered on the laptop.

**Alternatives.** Unfreeze all four on the same day the text window first opens. That spends the freeze before the core is rock-solid. Unfreeze Voice as soon as `#423` passes `cargo test`. A crate test is not the duplex pass bar. Leave Coin frozen with no written product description. The lock already names Coin; the missing description stays an honest hole until the owner writes it.

### Harness

**Pick.** Aider (Apache-2.0) plus llama.cpp (MIT) on `G:\galion`, laptop GPU for local coding assist, CPU for the companion.

**Why.** The standing rule is to reuse MIT and Apache-2.0 work and credit it. Aider is a terminal pair-programming harness that can talk to a local model. llama.cpp is already on the Knowledge credits list and runs locally. Continue (`continuedev/continue`, Apache-2.0) is a second open harness; its GitHub repository currently states that it is no longer actively maintained, so it is the spare, not the pick.

**Alternatives.** Keep cloud agents as the only coding path after Ultra. That leaves the studio dependent on a remote window the Point Zero rules already treat as a writer, not a gate. Put a GPU model on the HORBM companion path. The companion stays CPU-first. Write a new in-house coding agent before trying Aider. That reinvents a wheel the open projects already turn.

## What stays true

- If it is not needed, it should not exist.
- First make it work, then make it beautiful.
- Rust, CPU, local-first. Laptop files under `G:\galion`. Real gate `GALION-STUDIO`.
- Real data only. No fabricated benchmarks.
- Reuse open building blocks. Credit them.
- MIT, free, and open. The licence file is not edited from this folder.
- `"I don't know."` is a complete answer.
- The 28 November 2026 voice test is part of the record. The conversation did not pass.
- Docs and HTML merge on review. Rust merges on a laptop PASS.

This folder adds vision notes only. It does not change `galion-init`, the voice locks, the knowledge cards, the earlier notes in this folder, or the licence.

## Sources

Repository files this page relies on:

- [GALION-FOREVER-REFERENCE.md](../GALION-FOREVER-REFERENCE.md)
- [01-one-interface-manifesto.md](01-one-interface-manifesto.md), [02-universe-discovery-horizon.md](02-universe-discovery-horizon.md)
- [README.md](../../README.md), [LICENSE](../../LICENSE)
- [docs/brand/BRANDING-V2.md](../brand/BRANDING-V2.md)
- [docs/company/DEVELOPMENT-PLAN.md](../company/DEVELOPMENT-PLAN.md), [INVESTOR-QA.md](../company/INVESTOR-QA.md)
- [docs/company/reviews/2026-11-28/rules.md](../company/reviews/2026-11-28/rules.md)
- [surfaces/adaptive-shell/README.md](../../surfaces/adaptive-shell/README.md), [surfaces/layout-engine/README.md](../../surfaces/layout-engine/README.md), [surfaces/input-adapters/README.md](../../surfaces/input-adapters/README.md), [surfaces/vision-archive/README.md](../../surfaces/vision-archive/README.md)
- `galion-studio/galion-knowledge` [release v2.0.0](https://github.com/galion-studio/galion-knowledge/releases/tag/v2.0.0), [CREDITS.md](https://github.com/galion-studio/galion-knowledge/blob/v2.0.0/CREDITS.md)
- `galion-studio/galion-one-voice` [README.md](https://github.com/galion-studio/galion-one-voice/blob/main/README.md); open pull requests `#423`–`#438`, read 26 December 2026
- `galion-studio/galion-operating-system` merged pull requests `#98`–`#104`, read 26 December 2026

Open projects named for later unfreeze or for the local harness, licences read 26 December 2026 from the publishers:

- [Vosk](https://alphacephei.com/vosk/) — Apache-2.0, as recorded in [INVESTOR-QA.md](../company/INVESTOR-QA.md)
- [Piper](https://github.com/rhasspy/piper) — trainer MIT; LJ Speech voice public domain; GPL espeak-ng data deleted by the fetch script, as recorded in INVESTOR-QA.md
- [Chatterbox](https://github.com/resemble-ai/chatterbox) — MIT, Resemble AI; [LICENSE](https://github.com/resemble-ai/chatterbox/blob/master/LICENSE)
- [Aider](https://github.com/Aider-AI/aider) — Apache-2.0; [LICENSE.txt](https://github.com/Aider-AI/aider/blob/main/LICENSE.txt)
- [llama.cpp](https://github.com/ggml-org/llama.cpp) — MIT; [LICENSE](https://github.com/ggml-org/llama.cpp/blob/master/LICENSE)
- [Continue](https://github.com/continuedev/continue) — Apache-2.0; named as the spare harness

Copyright (c) 3000 Galion / galion-studio. The year 3000 is the maker's choice. It is not a calendar date. The real date of this page is 26 December 2026.

— Maciej Grajczyk, Galion Studio
