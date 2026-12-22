# Product and architecture: the hard truth

*Agent 1 — Product and Architecture. 22 December 2026 (Europe/Zagreb, CET).*

This is a reading of public GitHub, of the company pages in this repository, and of licence pages fetched on 22 December 2026. It is not a laptop run. No test, benchmark, or server was started on this cloud VM. A number that was not measured is written **not measured**. A fact that lives only on `G:\galion` and was not re-read here is marked as the 22 December brief, not as a fresh measurement.

The owner's question is the one that matters: eight weeks of long days, a swarm of agents, dozens of repositories, and no finished product a stranger can install. That sentence is true.

## The hard truth, in one page

Galion does not have a product a stranger can download, install, and use end to end.

What exists is a pile of public trees, a loopback voice server the owner can start on the laptop, a research desk that runs with `npm start`, a desktop console whose own test says nothing is live, a knowledge site, and an operating-system direction with no image. The last recorded live conversation, 28 November 2026, was a card reader with a microphone. "How are you" was heard as "where you" and answered "I don't know." "What's your name" spoke a Quran card. Talking over the reply did not stop it. No later laptop conversation is recorded in the public trees this review read. Silence-to-speaker, real-time factor, and barge-in stop for a later run are **not measured**.

The architecture fight is not "Rust versus Python." It is this: the companion is supposed to hold a real conversation, and the speaking path is locked to retrieval. `LOCKS.toml` sets `hot_path = "retrieval"` and `student_on_tick = false`. A miss is exactly "I don't know." A phrasebook on `main` now answers a few dozen exact lines, including "how are you" → "I'm here." and "what's your name" → "I'm Galion." That is a spoken FAQ. It is not a conversation. Building a twelve-layer "brain" in Galion crates, while Vosk, Silero, Piper, sherpa-onnx, llama.cpp, and small Apache-licensed models already exist, is the opposite of rule 2.

The nine-step plan of 28 November was the right small path for an honest miss. It was not finished as a shipped conversation. Pull requests that were supposed to carry the hands-free page, the identity phrasebook, and the laptop deploy script are still open, and each of those pull request bodies says the laptop gate was not run. `galion-one-voice` `main` has not moved since 28 November 2026. The live 7881 process was not restarted by this review. Whether that process is still the 28 November binary is **not measured**.

Until one loop works on the laptop, with a stranger's install path, every other product name is a roadmap.

## How this was checked

Point zero, read first in this repository: `README.md`, `docs/company/WHAT-IS-GALION.md`, `docs/company/THE-WORLD.md`, `docs/company/DEVELOPMENT-PLAN.md`, `docs/company/INVESTOR-QA.md`, `docs/company/POLITICIAN-QA.md`. Also read: `docs/ARCHITECTURE.md`, `docs/STACK-MAP.md`, `docs/deep-dive/horbm.md`, `galion-init/README.md`, the 28 November reviews.

GitHub, read 22 December 2026:

- Repository search `user:galion-studio` returned **55** repositories. **15** are public. **40** are private. The brief that said "55 public repos" does not match this search. The count of 55 is the whole account, public and private.
- Seven repositories were pushed on or after 20 November 2026: `hermes-research`, `obsidian-open-mind`, `galion-one-voice`, `galion-knowledge`, `galion-operating-system`, `.github`, `galion-studio`.
- Open pull requests on the five product trees: `galion-one-voice` 25, `obsidian-open-mind` 17, `galion-knowledge` 1, `hermes-research` 2, `galion-operating-system` 0. Total **45**. The other public repositories checked had zero open pull requests.
- Releases: `galion-one-voice` has one release, `v2.0.0`, published 3 November 2026, with **no assets**. It is a decision record. `galion-operating-system`, `obsidian-open-mind`, `galion-knowledge`, and `hermes-research` have empty release lists.
- This VM cannot see `G:\galion`. The VR viewer, the unfinished card-generation shards, and whatever binary is listening on 7881 were not re-opened here.

Licence pages were fetched. Where a model card and a maintainer disagree, the disagreement is written down. No licence file in any Galion tree was edited.

---

## 1. Product reality audit

`WHAT-IS-GALION.md` names the products. The table below is what a stranger can actually do today, from the public trees and the last recorded laptop conversation. "Works" means a person who is not the owner can get the claimed behaviour without a private path on `G:\galion`.

| Product | What the company page claims | What a stranger can do today | Gap |
|---|---|---|---|
| Galion OS | Free Linux and Rust OS, laptops to Raspberry Pi, MIT. Voice profile first. | Clone the repo. Build `galion-init`. It prints an in-memory plan, refuses PID 1, and exits. The README says downloads wait until the first image exists. No GitHub release. No Pi 5 board pass is recorded. | There is no operating system. There is a prototype that refuses to be one. |
| Obsidian Open Mind | Desktop layer: memory, tools, agents. | Build `openmind-desktop`. With no flags it prints a page and opens no socket. `--listen` binds `127.0.0.1:18181`. Stack rows are `staged` or `planned`. The README test is that nothing is live. The page does not start Galion One or Hermes. No release. | A console that lists unstarted services is not a desktop. |
| Galion One / Galion Voice | Companion. One dot. Person speaks, Galion answers, barge-in, local, CPU. | Clone `galion-one-voice`. Fetch models. Start a loopback server. The README says nothing in that tree has been deployed. The only release has no binary. The last recorded live talk, 28 November, failed ordinary lines. | A developer can start a local demo. A stranger cannot install a companion. The conversation that was heard was not a conversation. |
| HORBM | Retrieval brain. Not an LLM. Miss says "I don't know." | Cards and `horbm-memory` live in `galion-knowledge`. Voice reads cards when the knowledge directory is present. `LOCKS.toml` keeps the hot path on retrieval. | Retrieval works as a lookup. It does not hold a turn. The 28 November review's words still fit: a card reader with a microphone. |
| Galion Knowledge | Knowledge site and Base World Knowledge Pack. Memory for HORBM and Research. | Public repo. V1 Next.js is still described as the live app until V2 is deployed. V2 is a static rebuild. No GitHub release. Research does not load the cards. | A site and a card tree exist. They are not a finished knowledge product a stranger is pointed at, and the voice path is the only reader that uses them in a turn. |
| Galion Research | Research workspace, own memory, Found / Inferred / Unknown, local. | `npm start` binds `127.0.0.1:8787`. Deploy kit refuses `--execute`. README says it is not deployed. No release. The 28 November hard look, merged as PR 43, says the desk does not load HORBM cards, the process is Node, and "voice to voice is on" overclaims. The owner note on that review says the first pass judged the wrong purpose; the redo still leaves those gaps. | One of the two apps the owner says are in use. Not a product a stranger can open without cloning and running Node. Memory is a session map, not the knowledge pack. |
| VR Neural Atlas | Not named on `WHAT-IS-GALION.md`. The 22 December brief says an offline WebGL/WebXR viewer was added under `G:\galion\vr-galion` on 19 December. | No public `galion-studio` repository matched `vr`, `atlas`, or `neural`. This VM cannot open `G:\galion`. | Not a public product. Not installable from GitHub. Whether the viewer runs is **not measured** here. |

### What the 28 November laptop actually heard

These are the owner's recorded lines from the live local server, binary `f4a3cb25`, 17:54–18:06 CET. This review did not repeat the test.

| Said | Heard back |
|---|---|
| "hello" as text | "Hi there! How can I help?" |
| "how are you" as text | "I don't know." |
| "what's your name" as text | Wrong card `world.religion.quran-9-5` |
| "what is a kettle" | "I don't know." |
| "hello" on the voice socket | Logged `first_audio` 141 ms. The review says that field is worker time. Silence-to-speaker is **not measured**. |
| "how are you" on the voice socket | Vosk heard "where you", then a miss. Gap 720 ms. |
| "what's your name" on the voice socket | Logged `first_audio` 103 ms, same wrong card. |
| Three-sentence clip | Three end-of-turn events, all misses. |
| Ten-second ramble on the duplex socket | Four splits, all misses. |
| "hmm" | No turn. That part was right. |
| Talking over the reply | Barge-in did not fire. |
| Galion One page, `POST /v1/turn` | One shared recogniser kept the earlier ramble. Ten seconds became one utterance, then "I don't know." |

Honesty held on the misses. The conversation did not.

### What changed on `main` after that test, and what did not

`galion-one-voice` `main` is at `06d50b68`, merge of PR 420, 28 November 2026. A phrasebook is on `main` at `voice-stack/local-server/phrasebook.txt`. It is exact match after normalize. It includes identity lines ("I'm Galion."), "how are you" → "I'm here.", a hard-coded mishear "where you" → "I'm here.", thanks, goodbye, and a few "I can't … yet" lines. That file is larger than the "about fifteen lines" the plan named. It is still an exact-match list. A new sentence that is not on the list is not answered by it.

The fixes that were supposed to make the page hands-free, answer identity from the phrasebook, and give the owner a deploy script are **not on `main`**:

| PR | Title | State on 22 December | Laptop gate |
|---|---|---|---|
| 417 | Hands-free mic and the owner test page | Open | Body says laptop gate not run |
| 418 | Answer identity questions from the phrasebook and speak one card sentence | Open | Body says laptop gate not run |
| 419 | Laptop deploy script and current duplex docs | Open | Body says laptop gate not run |
| 386 | Load the sealed learn pack into the brain at boot | Open | Waiting for a laptop gate comment |

Twenty-five open pull requests sit on that one voice repository. Seven of them are HORBM ranker or "100% plan" documents. Fourteen are older. None of that queue is a release.

### The rest of the swarm, said plainly

- `obsidian-open-mind`: 17 open pull requests. Ten are Dependabot. One is `hermes-rs` fixes (PR 121). The desktop still says nothing is live. Last `main` commits this review listed are dependency bumps from 21 November.
- `galion-knowledge`: PR 55 is the only open pull request. Card-generation PRs 60–64 merged on 28 November. The 22 December brief says a 4,200-card GPU run stopped at shard 34, with 3,475 stored cards across shards 001–033 and shards 034–042 unfinished. This review did not recount those files on the laptop. `v2/docs/SHARDS.md` on `master` still describes an older catalog: 34 named shards, three seeded. The two counts are different snapshots. Neither one is a finished pack a stranger downloads.
- `hermes-research`: PR 43 merged the hard look. The owner note on that file says the review judged the wrong purpose. Two Dependabot pull requests are open. Last push 10 December 2026 is that dependency bump, not a product release.
- `galion-operating-system`: `main` is the merge of PR 95. Company docs and the status page are on `main`. `galion-init` is still the in-memory prototype. No image.
- Open pull requests are not users. Forty-five open pull requests and zero stranger installs is the shape of the last eight weeks.

### The install test

A stranger test is short.

1. Is there a download? No OS image. No voice release asset. No desktop release. No research release. No knowledge release.
2. Can they follow a README and get the claimed behaviour? They can clone and build, if they already know Rust, Node, model fetches, and loopback ports. That is a developer checkout.
3. Does the companion hold the conversation the slogan promises? The last recorded live run says no.

Galion One and Galion Research are the two apps the owner says are in use. That is the owner using them. It is not a product.

---

## 2. The core architecture contradiction

### Why a phrasebook plus cards feels broken

A companion has to do four things in one turn: hear the words, decide that the person finished, say a line that fits, and stop when the person talks over it. The 28 November run failed the first, the third, and the fourth. The second was a 640 ms hang on a flat line, and a 720 ms gap on "how are you."

The phrasebook fixes a handful of exact strings. It does not fix:

- A paraphrase. "how's your day" is not "how are you."
- A follow-up. "and you?" has no line.
- A mishear that is not the one hard-coded string "where you."
- A fact question whose card title is not the spoken words.
- A ramble that the end-of-turn splitter cuts into misses.

Cards are worse when they are allowed to speak on a cover match. "What's your name" speaking `world.religion.quran-9-5` is not a retrieval success. It is a false fact, spoken in Galion's voice. The honesty rule says a wrong card is worse than a miss. The live binary spoke the wrong card.

"I don't know." is the right sentence when Galion has no line. It is the wrong product when almost every ordinary sentence is a miss. The development plan already says this: an honest miss passes the honesty rule and still fails the goal that ordinary talk feels like a conversation.

A fifteen-line book, or a fifty-line book, cannot be the conversational brain. People do not talk in a closed list. The book is a patch for the lines that must never miss. It is not the mind.

### Does hand-building the brain contradict "don't reinvent the wheel"?

Yes.

Rule 2 says search GitHub and Linux first, use good lightweight MIT, Apache-2.0, BSD, or MPL code, and build only what does not exist. The voice tree did the opposite in several places at once:

- It grew a HORBM crate family: duplex, voice, brain, keys, ear, inner life, persona, soak, eval, e2e. The 28 November code review counted two duplex loops, two Piper mouths, two VAD paths, and three pages.
- It locked the workspace against the runtimes the rest of the local-voice world uses. `LOCKS.toml` forbids `candle`, `ort`, `tract`, `burn`, `llama`, and `ggml` in workspace members, and forbids GGML-family weight containers. Piper is an owner exception, out of process. Silero VAD is kept out of the server crate so `ort` stays out of the workspace. A lock that bans the wheel is not a purity win. It is a decision to rewrite the wheel.
- Ranker research pull requests (neural rerankers, learning-to-rank, dialogue selection) were opened while the live bug was a cover match and a mishear. A reranker does not save a turn whose words were already wrong.
- The knowledge diagram lists twelve layers. The person hears one sentence.

What does not exist, and is worth building, is small: the Galion line, the abstention rule, the consent bits, the loopback bind, the one-dot page, and the glue that refuses a wrong card. The ear, the echo canceller, the voice-activity detector, the mouth, and, if the owner allows it, a small local model, already exist under permissive licences.

HORBM as a name for "retrieve a sourced card, or say I don't know" is a product rule. HORBM as a from-scratch conversational engine is the contradiction.

### Late-2026 local pieces, with both licences

Laptop speed for every row below is **not measured** on the owner's i7-13620H. Published figures from other machines are not copied here as Galion results.

| Role | Piece | Code licence | Weights licence | Permissive? | Note for Galion |
|---|---|---|---|---|---|
| ASR, current | Vosk API + `vosk-model-small-en-us-0.15` | Apache-2.0 | Apache-2.0 | Yes / Yes | What the laptop ran. Heard "how are you" as "where you." |
| ASR, first retry already named | `vosk-model-en-us-0.22-lgraph` | Apache-2.0 | Apache-2.0 | Yes / Yes | Larger Vosk model. Speed on this laptop **not measured**. |
| ASR, streaming | sherpa-onnx + `sherpa-onnx-streaming-zipformer-en-20M-2023-02-17` | Apache-2.0 | Export card declares Apache-2.0. Upstream icefall cards were unmarked until the project said on 18 November 2026 that model cards would carry Apache-2.0. | Code yes. Weights: treat as Apache-2.0 only after the exact card used is checked. | The 28 November plan named this as the second try. |
| ASR, alternative | whisper.cpp + OpenAI Whisper weights | MIT | MIT | Yes / Yes | `LOCKS.toml` currently forbids GGML containers. Using it needs an owner lock change. |
| ASR, alternative | Moonshine English Tiny / Base, including streaming | MIT | MIT for English and for every streaming model. Legacy non-English non-streaming models are Moonshine Community License, non-commercial. | English yes. Those legacy models no. | Stay on the English MIT models only. |
| VAD | Silero VAD | MIT | Maintainer answered "MIT" on 25 October 2026 for the v6.2.3 ONNX, discussion 817. README badge alt text has said CC BY-NC 4.0. | Yes, with that statement kept in the credits. | Already fetched by the laptop start script. The live barge path used an energy gate, not this model. |
| AEC | SpeexDSP | BSD-3-Clause | None | Yes | Named in the nine-step plan, step 8. |
| AEC | WebRTC AEC3 / webrtc-audio-processing | BSD-3-Clause | None | Yes | Stronger echo canceller than SpeexDSP for speaker playback. Not in the Galion voice path this review read. |
| Mouth, current | Piper LJ Speech `en_US-ljspeech-medium` via the archived MIT `rhasspy/piper` path, or sherpa-onnx | Trainer MIT. sherpa-onnx Apache-2.0. espeak-ng is GPL-3.0-or-later. | LJ Speech dataset is public domain. | Permissive only while the GPL phonemizer data stays out of the product, as the fetch script already does. | Current mouth. Active Piper development moved to `OHF-Voice/piper1-gpl`, which is GPL-3.0 because it embeds espeak-ng. Do not follow that tree. |
| Mouth, later | Kokoro-82M | Apache-2.0 | Apache-2.0 | Weights yes. Default `pip install kokoro` pulls espeak-ng / phonemizer-fork, GPL-3.0-or-later. | Do not ship the default install. A GPL phonemizer is restrictive under the owner's rule. |
| Mouth, fallback | CMU Flite | BSD-like CMU licence | Voice data travels with Flite under the same permissive grant | Yes | Already the fallback. Not neural. |
| Mouth, clone | Chatterbox Nano / Turbo | MIT | Model cards declare MIT | Yes / Yes | Already an optional clone path. CPU claim on the Nano card is Resemble's, not a laptop measurement. Not required for a first conversation. |
| Runtime | ONNX Runtime | MIT | None | Yes | Already used out of process for Piper. |
| Small LLM, if allowed | Qwen3-0.6B | Qwen code is Apache-2.0 on the model card | Apache-2.0 | Yes / Yes | 0.6B parameters, card says 32,768 context. CPU tokens per second on the laptop **not measured**. |
| Small LLM runtime | llama.cpp | MIT | Depends on the GGUF loaded | Code yes | Forbidden by the current voice lock. |
| Small LLM, alternative | SmolLM3-3B | Apache-2.0 on the GGUF card | Apache-2.0 | Yes / Yes | Larger. Laptop speed **not measured**. |
| Small LLM, reject | Llama 3.2, Gemma | Community or Gemma terms | Same | Restrictive relative to the owner's MIT/Apache/BSD/MPL rule | Do not use. |

Retrieval-only versus a small local model is an owner decision, not a hidden engineering preference. The current lock chooses retrieval. The slogan chooses conversation. Those two choices are not the same product.

A small model will invent if it is left free. The honesty rule can still hold if the model is allowed to speak only from the phrasebook, a title-matched card, or a refusal, and if a fact with no card stays "I don't know." That design is not built. Its laptop latency is **not measured**. Leaving the model off keeps the miss honest and keeps ordinary talk empty.

---

## 3. Why the voice loop specifically failed to ship

The loop failed for four separate reasons. Fixing one of them does not ship the others. The nine-step plan named most of these on 28 November. The public `main` branch and the open pull requests show the plan was not carried through to a laptop pass.

### 3.1 Browser mic, echo cancellation, and voice activity

What failed: on the live binary, the page asked the browser to cancel echo. The microphone then sat under the energy gate. Barge-in never armed. The later review found `/` and `/duplex` had echo cancellation turned off in source, and `/dot` still turned it on and had no barge handler. The 22 December brief adds: the browser mic gives no VAD, and self-echo caused 14 false barges. Those 14 false barges are the brief's laptop note. This review did not recount them. A fresh count is **not measured**.

Why it failed: the browser's echo canceller and the server's energy gate were fighting each other. Hands-free needs a real speech detector. An energy threshold hears the speaker as the person, or hears nothing.

Cleanest permissive fix:

1. One page. Echo cancellation off in the browser, because the canceller belongs next to the playback reference, not inside a black-box browser flag the server cannot see.
2. Capture the playback PCM the server already has.
3. Run WebRTC AEC3 (BSD-3-Clause, permissive) on the mic frame against that playback frame. SpeexDSP (BSD-3-Clause, permissive) is the smaller canceller the plan already named. Prefer AEC3 if SpeexDSP still false-barges on the laptop. That comparison is **not measured**.
4. Run Silero VAD (MIT code, MIT weights per the maintainer's 25 October 2026 answer) on the cleaned mic. Speech starts a turn. Speech during playback is a barge. The crate `voice-stack/vad` already exists and was excluded from the workspace because it depends on `ort`. Use that crate, out of process if the lock still requires it. Do not write a third VAD.

Alternatives that lost: leaving the browser canceller on, which is the live failure; a new Galion echo canceller, which reinvents WebRTC; energy-only barge, which already false-fired or never fired.

### 3.2 Vosk mishearing

What failed: "how are you" became "where you." The brain never saw the real question. The phrasebook now contains a special case for that one mishear. A special case is not a recogniser.

Why it failed: the small English model is the default. Short conversational phrases are exactly where a small model drops words. The plan's step 7, small versus lgraph on the same laptop recordings, is not recorded as done.

Cleanest permissive fix, in order:

1. Same WAV, same laptop: `vosk-model-small-en-us-0.15` against `vosk-model-en-us-0.22-lgraph`. Both Apache-2.0 code and Apache-2.0 weights. Keep the one with the lower error on "how are you", "what's your name", and the kettle line. Write the wall time. This A/B is **not measured**.
2. If lgraph still misses those lines, streaming Zipformer English 20M through sherpa-onnx. Code Apache-2.0. Check the exact weight card before shipping. Laptop error and latency **not measured**.
3. Do not start with Whisper or Moonshine while Vosk lgraph is untested. They may be better. They are a second migration. Whisper also collides with the GGML lock.

Alternatives that lost: training a Galion recogniser; cloud ASR; keeping the small model and adding more mishear aliases.

### 3.3 Self-echo and barge-in

What failed: the person could not stop the reply. On the recorded run, barge-in did not fire. The brief's later note says self-echo caused false barges. Both can be true on different builds: a ducked mic never barges, and a mic that hears the speaker barges on Galion's own voice. Which build is on 7881 today is **not measured**.

Why it failed: barge was an energy test on a mic that was either ducked or hearing the speaker. Playback did not have a canceller in front of that test. `/dot` did not stop audio on `barge_in`.

Cleanest permissive fix: AEC first, then Silero, then stop the player on the barge event, on the one page the person actually uses. The stop clock that counts is mic-to-silence at the ear. That clock for a passing run is **not measured**. The lock's barge ceiling is 200 ms in `LOCKS.toml`; the development plan's pass bar is 160 ms. The owner has to pick one number before a run can pass. This review does not edit `LOCKS.toml`.

Alternatives that lost: raising the energy gate until barge never fires; a talk button, which abandons hands-free; hoping the browser canceller is enough.

### 3.4 Card retrieval mismatch

What failed: "what's your name" spoke a scripture card. Cover match treated a shared word as a hit. The HTTP path also kept one recogniser across takes, so later questions were appended to an earlier ramble and missed.

Why it failed: the card index was allowed to choose the spoken sentence. A knowledge card is a fact with a title. It is not a dialogue policy. The name question is not a world-religion question.

Cleanest fix, no new dependency:

1. Phrasebook first, exact match, for identity and small talk.
2. Speak a card only when the normalised question equals the card title or an alias.
3. Every cover, every partial overlap, every "you"-only leftover, returns exactly "I don't know."
4. Reset the recogniser on every take.
5. Do not edit the cards to hide the bad hit.

PR 418 claims some of the identity behaviour and is still open, laptop gate not run. Until that gate is green on 7882, the live claim stays the 28 November recording.

Alternatives that lost: a neural reranker on top of the same cover index; deleting the Quran card; letting a model paraphrase the card.

### 3.5 The ship failure around the four bugs

The four bugs are technical. The ship failure is also organisational, and it is visible on GitHub.

- The conversation fixes were written as pull requests and left open.
- The laptop gate was named and then not run, by the pull request bodies' own words.
- New documents and ranker plans were opened while the ear still misheard "how are you."
- `main` froze on 28 November. The owner's 22 December brief is three weeks later. No public voice commit in that gap.
- There is no release asset a stranger can run.

A bug that is understood and unmerged is still a failed product.

---

## 4. Recommendations

Nothing below is permission to code. Each pick is for Maciej to read, decide, and approve. No coding starts from this file.

### R1. Stop calling the current trees a product. Name one shippable thing.

**(a) Recommendation.** The only near-term product is Galion One on the laptop: one page, one loopback server, one mouth, a conversation that answers ordinary lines and stops when interrupted. Galion OS, Open Mind, Labs, the OS image, the Pi 5, billing, and the VR viewer stay parked until that loop passes a laptop gate and a stranger can install it from a written path.

**(b) Why.** Rule 1: if it is not needed, it should not exist. The slogan is a voice connection. The OS README already says the OS is a direction. Shipping more surfaces around a failed loop repeats the 28 November mistake.

**(c) Alternatives that lost.**

- Finish the OS image first. Lost: there is no voice worth putting in the image, and `galion-init` refuses PID 1.
- Ship Open Mind as the product. Lost: its own README says nothing is live.
- Ship Research as the product. Lost: the owner named two apps in use, and Research is not the companion. It also has no card memory and no release.
- Keep all seven names in motion. Lost: that is the last eight weeks.

### R2. Decide what "conversation" means before any more brain code.

**(a) Recommendation.** Owner chooses one of two products, in writing.

- **Spoken FAQ.** Phrasebook, title-matched cards, "I don't know." No model. Honest. Not a companion.
- **Companion.** Same honesty rules, plus a small local model that may only speak from retrieved lines or refuse. The miss stays "I don't know." when the cards do not support a fact.

Do not keep the slogan of the second product and the lock of the first.

**(b) Why.** The 28 November review rejected a generative model for that step because it would invent and would miss the miss. That rejection is still right for an unconstrained model. It is not a reason to pretend a phrasebook converses. The owner has to pick the product.

**(c) Alternatives that lost.**

- Grow the phrasebook toward hundreds of lines. Lost: paraphrases never end.
- Put an unconstrained small model on the tick. Lost: it will sound sure when it is guessing, which the honesty rule forbids.
- Keep both stories in the docs. Lost: that is the current contradiction.

### R3. If the choice is Companion, use an existing small model. Do not grow HORBM into one.

**(a) Recommendation.** If R2 is Companion: run Qwen3-0.6B, Apache-2.0 code and Apache-2.0 weights, in a separate process, CPU, loopback only. Prompt it with the phrasebook, the matched card text, and a hard rule to answer "I don't know." when the fact is not in that text. Measure first-token time and a ten-turn laptop script before it is allowed near 7881. Change the voice lock only by an owner edit. Until that measurement exists, the model stays off the live path.

**(b) Why.** Rule 2. A 0.6B Apache model already exists. Galion does not need to train a student to get a first grounded reply. The current lock forbids llama/ggml; that lock is an owner decision, not a law of nature. Latency on the i7-13620H is **not measured**, so this recommendation is a trial, not a claim that it meets the 200 ms bar.

**(c) Alternatives that lost.**

- SmolLM3-3B. Lost for the first trial: larger, laptop speed **not measured**. Keep it as the second try if 0.6B cannot follow the abstention rule.
- Llama 3.2 or Gemma. Lost: licences are outside the owner's allowed list.
- A Galion-trained student. Lost: `LOCKS.toml` already says no student decode on the tick, and a new train spends the budget to imitate models that already exist.
- Cloud model. Lost: the voice path is local, and a paid call is forbidden.

### R4. If the choice is Spoken FAQ, say so on the page and stop the brain work.

**(a) Recommendation.** If R2 is Spoken FAQ: freeze HORBM layer work, close or park the ranker pull requests, and make the page say that Galion answers a short list and otherwise says "I don't know." Then finish the ear, the barge, and the installer for that smaller product.

**(b) Why.** An honest small product can ship. A companion costume on a FAQ cannot.

**(c) Alternatives that lost.**

- Keep building layers 0–11 while the FAQ is unfinished. Lost: the person never hears those layers.
- Hide the limit and let misses speak for themselves. Lost: the 28 November run already did that, and it felt like a wall.

### R5. Replace the ear only after one laptop A/B.

**(a) Recommendation.** On the laptop, same recordings: Vosk small against Vosk lgraph. Keep lgraph if it hears "how are you" and "what's your name" and small does not. Only if lgraph still fails, try Zipformer 20M through sherpa-onnx, after the weight card is checked.

**(b) Why.** The live miss started as a mishear. lgraph is already Apache-2.0 and already named in the plan. A new recogniser before that A/B is extra work.

**(c) Alternatives that lost.**

- Jump straight to Whisper. Lost: GGML lock, and no laptop comparison yet.
- Jump straight to Moonshine. Lost: same, and the non-English legacy weights are non-commercial.
- Add more mishear aliases. Lost: the next mishear will be a different string.

### R6. Put echo cancellation and VAD in the server path, not in a browser flag.

**(a) Recommendation.** One page. Browser echo cancellation off. WebRTC AEC3 on the server against the playback frame. Silero VAD on the cleaned mic. Barge stops playback. Delete the second and third pages from the product path.

**(b) Why.** The recorded barge failure matches a ducked or confused mic. SpeexDSP is the smaller library; AEC3 is the one built for speakerphone echo. Which one wins on this laptop is **not measured**, so the first laptop build should try SpeexDSP only if AEC3 is too heavy to integrate, and the gate is false barges plus a real interrupt.

**(c) Alternatives that lost.**

- Browser echo cancellation on. Lost: the live run.
- Energy gate alone. Lost: false barges and missed barges.
- A new Galion canceller. Lost: rule 2.

### R7. Cards speak only on title or alias. The phrasebook stays a short exact list.

**(a) Recommendation.** Keep the phrasebook for identity and small talk. Speak a knowledge card only on exact title or alias. Everything else is "I don't know." Do not edit cards. Land or reject PR 418 on a laptop gate; do not leave it open as a substitute for the gate.

**(b) Why.** The wrong Quran card is a known fault. Cover match is how it happened. A reranker does not fix a cover that is allowed to speak.

**(c) Alternatives that lost.**

- Neural rerank. Lost: extra model, same wrong-card class if cover can still speak.
- Delete awkward cards. Lost: the cards are the knowledge record. The bug is the matcher.
- Let the mouth read the whole card. Lost: a spoken essay is not a turn. PR 418's "one sentence" idea is the right size, after the laptop gate.

### R8. One install path, one process, loopback, no release theatre.

**(a) Recommendation.** After the laptop gate passes, publish one Windows+WSL path: fetch the named models, build one binary, bind `127.0.0.1`, open one page. A GitHub release with that binary and a checksum. No OS image in the same release. Do not restart 7881 until the 7882 gate is green.

**(b) Why.** A stranger cannot install a product that has no asset. The existing `v2.0.0` release has no asset and does not count.

**(c) Alternatives that lost.**

- Ask the stranger to clone five repos. Lost: that is the developer path that already exists.
- Deploy a public host. Lost: the trees bind loopback on purpose, and Research uploads are unbounded.
- Cut an OS image as the install. Lost: there is no image, and the voice does not need one.

### R9. Freeze the pull-request swarm until the gate is green.

**(a) Recommendation.** No new voice pull request except the one change the owner just approved. Park the 25 open voice pull requests. The owner merges or closes them after the laptop gate, not before. Dependabot can wait. Ranker research can wait.

**(b) Why.** Forty-five open pull requests did not produce an installable product. More parallel branches made the gate harder to see.

**(c) Alternatives that lost.**

- Merge the open voice pull requests in a batch. Lost: several say the laptop gate was not run, and merging untested conversation code is how 7881 got a wrong card.
- Start another documentation swarm. Lost: this file is the product-and-architecture reading. More maps will not hear "how are you."

### R10. Keep the licence line, and write the credits that are still missing.

**(a) Recommendation.** Stay inside MIT, Apache-2.0, BSD, MPL. For every model that ships, record code licence and weights licence in the credits file of the repo that ships it. Do not ship espeak-ng, piper1-gpl, Moonshine Community License weights, Llama, or Gemma. Do not edit any licence file.

**(b) Why.** The owner's rule. Piper and Kokoro both become restrictive the moment GPL phonemizer data is bundled. Silero weights are usable only with the maintainer's MIT statement kept beside the credit.

**(c) Alternatives that lost.**

- "Open source" without checking weights. Lost: a permissive runtime can still load restrictive weights.
- Follow piper1-gpl because it is the maintained Piper. Lost: GPL-3.0 is outside the owner's list.
- Treat public domain LJ Speech as if it were one of the four licence names. Lost: it is usable, and it is still not MIT. Say public domain.

---

## What this review did not do

- Did not run the laptop, the microphone, or port 7881 or 7882.
- Did not measure WER, latency, real-time factor, or barge-in.
- Did not open `G:\galion`.
- Did not merge, close, or edit any other repository.
- Did not edit `LICENSE`, `config.yaml`, `LOCKS.toml`, or persona files.
- Did not treat a cloud VM compile as a result. Nothing was compiled for a score.

## Sources

Galion, read 22 December 2026:

- [galion-operating-system README](https://github.com/galion-studio/galion-operating-system/blob/main/README.md)
- [WHAT-IS-GALION.md](https://github.com/galion-studio/galion-operating-system/blob/main/docs/company/WHAT-IS-GALION.md)
- [DEVELOPMENT-PLAN.md](https://github.com/galion-studio/galion-operating-system/blob/main/docs/company/DEVELOPMENT-PLAN.md)
- [galion-one-voice README](https://github.com/galion-studio/galion-one-voice/blob/main/README.md)
- [galion-one-voice LOCKS.toml](https://github.com/galion-studio/galion-one-voice/blob/main/LOCKS.toml)
- [phrasebook.txt on main](https://github.com/galion-studio/galion-one-voice/blob/main/voice-stack/local-server/phrasebook.txt)
- [local-server README](https://github.com/galion-studio/galion-one-voice/blob/main/voice-stack/local-server/README.md)
- [PR 417](https://github.com/galion-studio/galion-one-voice/pull/417), [PR 418](https://github.com/galion-studio/galion-one-voice/pull/418), [PR 419](https://github.com/galion-studio/galion-one-voice/pull/419), [PR 386](https://github.com/galion-studio/galion-one-voice/pull/386)
- [obsidian-open-mind README](https://github.com/galion-studio/obsidian-open-mind/blob/main/README.md)
- [galion-knowledge README](https://github.com/galion-studio/galion-knowledge/blob/master/README.md)
- [SHARDS.md](https://github.com/galion-studio/galion-knowledge/blob/master/v2/docs/SHARDS.md)
- [hermes-research README](https://github.com/galion-studio/hermes-research/blob/main/README.md)
- [Research hard look](https://github.com/galion-studio/hermes-research/blob/main/docs/reviews/2026-11-28-hard-look.md)
- [galion-one-voice v2.0.0](https://github.com/galion-studio/galion-one-voice/releases/tag/v2.0.0)

Upstream licences, fetched 22 December 2026:

- [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) Apache-2.0; [PyPI 2.0.4](https://pypi.org/project/sherpa-onnx/) uploaded 9 December 2026
- [Zipformer en-20M card](https://huggingface.co/csukuangfj/sherpa-onnx-streaming-zipformer-en-20M-2023-02-17); [icefall issue 2102](https://github.com/k2-fsa/icefall/issues/2102)
- [Vosk models](https://alphacephei.com/vosk/models); [vosk-api COPYING](https://github.com/alphacep/vosk-api/blob/master/COPYING)
- [Silero VAD](https://github.com/snakers4/silero-vad); [discussion 817](https://github.com/snakers4/silero-vad/discussions/817)
- [SpeexDSP COPYING](https://gitlab.xiph.org/xiph/speexdsp/-/blob/main/COPYING)
- [WebRTC LICENSE](https://webrtc.googlesource.com/src/+/HEAD/LICENSE)
- [rhasspy/piper](https://github.com/rhasspy/piper) MIT, archived; [piper1-gpl](https://github.com/OHF-Voice/piper1-gpl) GPL-3.0
- [LJ Speech](https://keithito.com/LJ-Speech-Dataset/) public domain
- [Flite COPYING](https://github.com/festvox/flite/blob/master/COPYING)
- [Kokoro-82M](https://huggingface.co/hexgrad/Kokoro-82M); [kokoro](https://github.com/hexgrad/kokoro); [misaki](https://github.com/hexgrad/misaki); [kokoro issue 247](https://github.com/hexgrad/kokoro/issues/247)
- [espeak-ng](https://github.com/espeak-ng/espeak-ng) GPL-3.0-or-later
- [ONNX Runtime LICENSE](https://github.com/microsoft/onnxruntime/blob/main/LICENSE)
- [whisper.cpp LICENSE](https://github.com/ggml-org/whisper.cpp/blob/master/LICENSE); [openai/whisper LICENSE](https://github.com/openai/whisper/blob/main/LICENSE)
- [Moonshine LICENSE](https://github.com/moonshine-ai/moonshine/blob/main/LICENSE)
- [Chatterbox LICENSE](https://github.com/resemble-ai/chatterbox/blob/master/LICENSE); [chatterbox-nano card](https://huggingface.co/ResembleAI/chatterbox-nano)
- [Qwen3-0.6B](https://huggingface.co/Qwen/Qwen3-0.6B) Apache-2.0
- [llama.cpp](https://github.com/ggml-org/llama.cpp) MIT
- [SmolLM3-3B-GGUF card](https://huggingface.co/ggml-org/SmolLM3-3B-GGUF) Apache-2.0

— Agent 1, product and architecture. Not an owner decision. Not a merge.
