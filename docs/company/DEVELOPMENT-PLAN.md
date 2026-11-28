# Development plan

*Maciej Grajczyk, Galion Studio · 2026-11-28 (Europe/Zagreb, CET, UTC+1).*

This is the plan for Galion from the work in front of us to a large company. A phase is a goal until a file in a Galion repository, or a laptop measurement, records it as done.

Status words follow the brand guide. **In development** means underway and not finished. **Roadmap** means a later profile or image. **Planned** means a price or a host that is written down and is not on sale. **Goal** means a direction for the company. A goal is not a fact, a user count, or a revenue.

The real gate is the owner's laptop: Windows plus WSL Ubuntu, an Intel i7-13620H, as the owner named it for this work on 28 November 2026. A number from a cloud VM is not a result. Where this plan has no measurement, it says **not measured**.

The short description of the products is [WHAT-IS-GALION.md](WHAT-IS-GALION.md).

## Now — make HORBM talk for real

### Goal

HORBM has to feel like a duplex model on the laptop. The person speaks. Galion answers with a line it is allowed to say, or with exactly "I don't know." The person can stop the reply by talking over it. Ordinary talk is no longer a wrong card or a stranger's sentence.

### What the laptop heard on 28 November 2026

Live local server, binary `f4a3cb25`, 17:54–18:06 CET. These are the owner's measurements. This plan does not add any.

| What was said | What came back |
|---|---|
| "hello" as text | "Hi there! How can I help?" from the smalltalk-hello card |
| "how are you" as text | "I don't know." |
| "what's your name" as text | The wrong card, `world.religion.quran-9-5` |
| "thanks" | Accepted |
| "what is a kettle" | "I don't know." |
| "hello" on the voice socket | `first_audio` 141 ms |
| "how are you" on the voice socket | Heard as "where you", then a miss, gap 720 ms |
| "what's your name" on the voice socket | `first_audio` 103 ms, and the same wrong card |
| A three-sentence clip | Three end-of-turn events, all "I don't know." |
| A ten-second ramble on the duplex socket | Four splits, all misses |
| "hmm" | No turn. That part is right |
| Talking over the reply | Barge-in did not fire |
| The Galion One page, `POST /v1/turn` | One shared recogniser kept the earlier ramble, so every later take missed. Ten seconds of speech became one utterance, then "I don't know." |

The same day's review says `first_audio` on that path is worker time until samples exist, and `gap_ms` is the distance between two frame starts. Silence-to-speaker, and the time from a real interrupt to silence at the ear, are **not measured** for that run.

The English conversational prefix stores the chance that the person has finished, and completions of the person's own words. It stores no reply. Prompt and response pairs live only in research dialogues on the laptop. Those sets are research-only and non-commercial. They are not the product's voice.

The review's verdict, from four readings, was unanimous: a card reader with a microphone.

### The nine steps

The review's combined path is the path this plan follows. On 28 November 2026 the owner decided to take that path: the reply pack comes off the speaking path, and a Galion phrasebook takes its place. Each step is done only if the one before it is still true on the laptop. The live local service on port 7881 stays up. The test server binds `127.0.0.1:7882` only, with a port flag. It does not listen until someone starts it.

1. An honest silence-to-speaker timer, and an honest mic-to-stop timer. Later steps are judged on those clocks.
2. The reply pack comes off the speaking path. An owner-written Galion phrasebook of about fifteen lines takes its place. The owner decided this on 28 November 2026, superseding the earlier instruction to use that pack to reply. The reason to take the pack off is in the risks below.
3. A knowledge card is spoken only on an exact title or alias. A cover match returns "I don't know." The cards themselves are not edited.
4. Echo cancellation is off on every page, and the one-dot page stops playback on barge-in.
5. Nods and the wait-hum leave the live tick. The line that will actually be spoken is the line that is prepared ahead.
6. A finished line yields at about 240 ms. The 640 ms hang stays for fillers and unfinished words. The floor that currently refuses a setting under 480 ms is unlocked.
7. On the laptop, the same recordings, Vosk small against the larger lgraph model. A streaming Zipformer ear is the second try, and only if the first try is not enough. Its model card is checked before anyone ships it.
8. SpeexDSP in front of the barge gate, and Silero for speech on speakers. The simpler mic fixes in steps 4 and 5 come first.
9. After the test on port 7882 is green, unlink the unused speaking-path pieces from the local server. Leave the git history. Do not mix that cleanup with the behaviour change.

The review's budget for these nine steps is nothing. An optional offline draft of phrasebook candidates, for the owner to accept or throw away, was named and is not on the voice path. The charge is **not measured**. It waits for an explicit yes. The voice path stays on the CPU, on the laptop, with no paid call.

### What ships in this phase

A local test server on `127.0.0.1:7882`. One page. One recogniser, reset on every HTTP take. One mouth for the short line. A phrasebook the owner writes, stored with the server, outside the knowledge cards. Cards spoken on title or alias only. "I don't know." on every other turn. Barge-in that stops the sound the person hears. The research pack may stay on disk for a log. It is not spoken.

Knowledge cards are left alone. `GALION_HORBM_KNOWLEDGE` is not written by this work.

### How we prove it

Proof is a laptop run. A cloud VM compile can show that the code builds. It cannot pass this phase.

Text, on port 7882:

- "hello" stays a short greeting.
- "how are you" and "what's your name" are phrasebook lines, or exactly "I don't know."
- Neither line is `world.religion.quran-9-5`, and neither line is another person's name.
- "what is a kettle" is "I don't know." unless a card title is that question.

Voice, on the same server, with the timers from step 1:

| Gate | Pass | 28 November against that gate |
|---|---|---|
| Real-time factor | Under 1. Target under 0.3 | **not measured** on that live conversation |
| Chunk time | p95 under 80 ms per 80 ms chunk | **not measured** as the conversation the owner heard |
| First audio | Under 200 ms, silence to speaker | Log says 141 ms and 103 ms. The review says those fields are worker time. Silence-to-speaker is **not measured** |
| Response gap | p50 under 300 ms | 720 ms on "how are you". That misses |
| Barge-in stop | At or under 160 ms | Did not fire |
| A miss | Exactly "I don't know." | This part held, on the turns that missed |

An honest miss passes the honesty rule. It still fails the goal that ordinary talk feels like a conversation. Both results are written down. A green script that never opens a microphone does not close the gate.

### Risks

- Shipping the pack speaks other people's lines. The earlier instruction to use it to reply was superseded by the owner's decision of 28 November 2026. The review recorded the mix as restrictive: DailyDialog is CC BY-NC-SA 4.0, EmpatheticDialogues is CC BY-NC 4.0, OpenSubtitles-en is CC BY-NC, and Blended Skill Talk and PersonaChat/ConvAI2 are CC BY 4.0. The built mix follows the non-commercial terms. Those files stay off the product and out of git.
- A short cover can still speak a wrong fact if step 3 is skipped. Confidence alone did not make the name question safe on every card shape.
- The recogniser can change the question before the brain sees it. "how are you" became "where you".
- A flat sentence that waits 640 ms cannot show a gap under 300 ms. Lowering the pause before the honest timer exists would only move the lying clock.
- Echo cancellation on the browser held the live microphone under the energy gate. Speakers can then do the opposite and hear Galion as the person. Step 8 exists for that, after step 4 is measured.
- Preparing audio early is useless if the stored line is a hum, or if the id does not match the line that will be spoken.
- The phrasebook is about fifteen lines. It will not answer a new sentence. That miss is "I don't know." Pretending otherwise is the failure this phase refuses.

### What we will not do

- We will not add, change, or write HORBM knowledge cards.
- We will not commit the dialogue sets, or anything built from them. Build steps that need them run on the laptop and write to gitignored paths.
- We will not put a paid API, a cloud model, or a GPU on the voice path.
- We will not restart or retarget the live service on port 7881.
- We will not claim a mood. The learned detector is not shipped.
- We will not treat a nod, a hum, or a synthetic fall as a passed conversation.
- We will not open a listener on anything except `127.0.0.1`, and nothing listens by default.
- We will not take code outside MIT, Apache, BSD, or MPL. Every project we do use is credited in `CREDITS.md`. A restrictive licence, including GPL data and a non-commercial corpus, stays off the product. This plan does not edit a licence file.

## Next — learning, only with consent

### Goal

Galion can remember what the person asked it to remember, and the phrasebook and the cards can grow. Growth goes through a person. A live call does not teach itself.

### What ships

The voice notes already describe the shape. The learn pass is offline and denies by default. One sourced row is the unit. Withdraw leaves none. The person diary stays separate from truth cards, and it stays closed until `grant`. The episodic store opens for the trimmed word `grant`. A diary scan is built when `remember` is granted. This phase makes that the product rule and proves it on the laptop. The 28 November conversation test did not show a granted learn.

Phrasebook lines grow only when the owner accepts them. New knowledge cards are written only through the knowledge review: a source, a date, a speaker, the schema, and the truth gate. The voice process does not write `GALION_HORBM_KNOWLEDGE`.

Remember and learn are opt-in. Consent starts denied, which is already the voice lock. Without the grant, the voice stays plain, and the diary stays shut.

### How we prove it

On the laptop, with the test server, and with the live 7881 service left alone:

- A session that has not granted memory stores no person row. That check is the product rule. A laptop log of it is **not measured** until this phase is run.
- After `grant`, one sourced row can be recalled in that session.
- Withdraw, or the end of consent, leaves none.
- A candidate phrasebook line does nothing until the owner accepts it.
- A candidate card does nothing until review. The truth gate exits 0 only when that card has no hard failure. Warnings stay in the report.
- The knowledge directory's files are unchanged by the voice process. A diff that shows a card write fails the phase.

No quality score for "she feels like she knows me" is published. That feeling is not a measurement.

### Risks

- A granted diary can hold something the person later regrets. Withdraw has to be real, not a flag that leaves the row.
- A learned line can become a second, unreviewed persona. The phrasebook rule is there to stop that.
- Research dialogues are the wrong teacher. They are other people's turns, and the non-commercial mix cannot ship.
- The notes and the binary the laptop ran may differ. The laptop test is the gate. A comment that says deny-by-default is not the proof.

### What we will not do

- We will not train the product mouth on DailyDialog, EmpatheticDialogues, Blended Skill Talk, PersonaChat/ConvAI2, or OpenSubtitles-en.
- We will not learn in silence, and we will not turn a miss into a guess so the diary looks full.
- We will not read mood in a workplace or a classroom.
- We will not write a knowledge card from a conversation.
- We will not put a generative model on the tick so that learning "just talks." The cost of "I don't know." stays.

## Later — the system around the voice

### Goal

The voice that passed the laptop gate sits in the rest of Galion: the OS voice profile, the Open Mind desktop, the Hermes GUI, the research desk as a product people can open, and the two planned prices, still as prices until billing is actually decided.

### What ships

These are the shapes the repositories already name. This phase builds them. It does not reclassify them as done.

| Piece | What the notes already say | Status today |
|---|---|---|
| Galion OS Voice | First image profile. No display server. At most one dot. Hermes off the device, outside the 80 ms path. `galion-init` and the Open Mind contract are the shared base | Roadmap. The image is not built in this repository. `galion-voiced` and `galion-probe` are named and absent here |
| Open Mind desktop | Local console. `--listen` binds loopback. Rows are staged or planned. The page does not start the stack | The binary is in the public tree. "Nothing is live" is the test the desktop README names |
| Hermes GUI | Later profile. One window, one gradient, one prompt field. Which Hermes binary is an owner pick | Roadmap |
| Galion Research desk | Local desk on `127.0.0.1:8787`. Own memory. No voice model. Offline when the upstreams are quiet. Found, Inferred, Unknown | The app runs locally. It is not deployed. `research.galion.app` is a DNS step this repository does not perform |
| Plus and Ultra | Plus is Galion One at $20 / €20 per month. Ultra is Galion Research at $220 / €220 per month. Galion OS stays free forever. Galion Voice has no price of its own | Planned. Billing is not live. `paid_tiers` stays false. Switching that lock is an owner edit, with counsel |

A first-start screen in the desktop session notes offers Galion One, Galion Research, and Desktop, all on loopback. That screen is part of this phase's proof only when those addresses are the real programs, not entry pages that merely name them.

### How we prove it

Each row needs a fact this repository can point at.

- Galion OS Voice: the root README lists a download, and the image's init is the one the packaging note describes. Today the README says downloads wait until the first image exists.
- A Raspberry Pi 5: `docs/PI5.md` records a board pass. Today that page's board fields are empty. A virtual-machine run stays an emulator reading.
- Open Mind: the desktop test that says nothing is live is retired only when a person can start the named rows and the page shows that. A staged label is not that proof.
- Hermes GUI: a later profile, named as such, until a build exists. Which Hermes binary remains an owner pick. This plan does not pick it in prose.
- Research: a person chooses a deploy. The kit refusing `--execute` is the current proof that nobody deployed it from the repo. A public host is a separate decision.
- Prices: the pages may keep showing $20 / €20 and $220 / €220. A checkout exists only after the owner changes `paid_tiers` with counsel, and a ledger line records it. Until then, a page with a payment form fails this phase.

No revenue figure belongs in the proof. None is published.

### Risks

- Two desktops, two voice loops, and a research engine that can call a local gateway are easy to describe as one product. The architecture map says the programs do not discover each other. This phase keeps that, until a person wires a loopback URL on purpose.
- The research desk accepts any file, with no type list and no size cap, and the turn hears a short prefix. That is a limit to close before a deploy, not a story to skip.
- Billing on MIT code needs counsel. Writing the price on a page is not a business.
- The voice gate can pass while the OS image is still absent. Shipping a slide of the image before the file exists repeats the 28 November mistake: a real clock, and nothing of Galion's to say.

### What we will not do

- We will not publish an OS image that is a virtual-machine log.
- We will not put Hermes on the 80 ms voice path, or on the Galion OS Voice device.
- We will not turn `paid_tiers` on from this document.
- We will not draw the One dot on the research desk, and we will not advertise a Samantha/Jarvis switch as shipped.
- We will not deploy the landing pages, or change DNS, from this repository.

## Long term — a large company

This section is goals. It is not a forecast. No market size, no revenue, no user count, and no valuation is stated, because no Galion file contains one.

### Goal

Galion Studio keeps a local, honest, CPU-first product line, with an open community around it, and earns enough to employ more than one maintainer. "A large company one day" is the owner's aim. It is not a plan with dates or a headcount.

### What the goals are

**Products.** Galion OS stays free forever. Galion One and Galion Research are the two paid lines already written down, at the planned prices, and only after billing is real. Galion Voice stays inside Galion One. HORBM stays a retrieval brain that can say "I don't know." Further products are not decided.

**Open-source community.** Galion Labs is the community arm. The kit is in this repository: contributing, conduct, governance, security. The steward is Maciej Grajczyk, and he is the only maintainer until he names others in `labs/GOVERNANCE.md`. The `galion-labs` organisation is created by him in the GitHub UI, when he chooses. A community that exists as a folder is the current fact. A community with other maintainers is a goal.

**Hardware partners.** The documented board target is a Raspberry Pi 5, with Raspberry Pi OS staying the operating system and Galion arriving as seeds. No partner agreement is in the files read for this plan. A partner is a goal. It is not decided.

**Revenue lines.** Three lines are written. One is free forever: Galion OS, MIT, no account, no licence key. Plus and Ultra are planned prices, and billing is not live. Any other line, including support, hardware, or a hosted option, is not decided. No revenue has been published, so this plan states none.

### How a goal becomes a fact

A goal is true when a repository file records it, or when the laptop measures it. Examples this plan refuses to invent:

- A user count. Not published. Say nothing.
- A revenue. Not published. Say nothing.
- A valuation, a round size, a runway. Not decided.
- A signed hardware partner. Not decided.
- A registered company, a cap table, a board. Not described in the files this plan read. Not decided.

### Risks

- MIT lets anyone ship the same code. That is the licence. A moat that depends on hiding the source does not exist here.
- One steward is a single point of failure. Naming that is the honest risk. A hiring plan is not decided.
- A company that needs the voice to feel finished is waiting on the Now phase. The 28 November test did not pass the conversation.
- A price on a page can be mistaken for a business. `paid_tiers` is still false.
- Open source and a paid companion can pull apart. Counsel is the gate, already written in the governance note. This plan does not design the contract.

### What we will not do

- We will not publish a market size, a forecast, or a valuation to fill a slide.
- We will not close the code. Galion stays open by default. What we build stays MIT, free and open for everyone, and we give it back.
- We will not call Labs a paid tier.
- We will not move the voice loop to a cloud GPU to look further along.
- We will not hire, incorporate, or sign a partner from this document. Those acts are the owner's, and they are not decided here.
- We will not use Wikipedia as a knowledge source. That is an owner working rule for this work. It is not yet a line in the knowledge schema. The published rule remains: a claim names its source, its date, and who said it, and a missing source stays unsourced.

## What stays true in every phase

- If it is not needed, it should not exist. Make it work, then make it beautiful.
- Galion is open by default. Everything we build stays MIT, free and open for everyone, and we give it back. We use only open-licensed code (MIT/Apache/BSD/MPL) and credit every project in `CREDITS.md`. This is the owner's line of 28 November 2026.
- Rust, on the CPU, on the person's machine, for the voice path. No paid API and no cloud model call on that path.
- Real numbers only. An unrun gate stays open.
- A miss is "I don't know." A wrong card is worse than a miss.
- Consent starts denied.
- The knowledge cards stay as they are unless a reviewed change lands in the knowledge repository, by the owner, through that repository's review. This plan does not make that change.
- Galion OS is free forever. The planned prices stay planned until billing is live.

Copyright (c) 3000 Galion / galion-studio. The year 3000 is the maker's choice. It is not a calendar date. The real date of this plan is 28 November 2026.

— Maciej Grajczyk, Galion Studio
