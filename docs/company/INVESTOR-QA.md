# Investor questions

*Maciej Grajczyk, Galion Studio · 2026-11-28 (Europe/Zagreb, CET, UTC+1).*

These are hard questions, with the answers the repositories support. A figure that is not in a Galion file is **not decided** or **not measured**. The product description is [WHAT-IS-GALION.md](WHAT-IS-GALION.md). The phases are [DEVELOPMENT-PLAN.md](DEVELOPMENT-PLAN.md).

Galion Studio is the maker. Galion Labs is the name on the licence. A registered company, a cap table, and a board are not described in the files this note read.

## 1. What is Galion, in one minute?

G.A.L.I.O.N. means General Autonomous Local Intelligence Open Network. It is a local, CPU-first system: an operating-system direction, a desktop layer, a companion with one voice, a research desk, and a retrieval brain that answers from cards. When it does not know, it says "I don't know." The licence is MIT. Galion OS is free forever. Two prices are written down and are not on sale.

## 2. What can a person actually use today?

A person can build and run the public trees on their own machine. The research desk starts locally and binds `127.0.0.1`. The Open Mind desktop builds, and with no flags it opens no socket. The voice tree has a local screen and a loopback server. Its README says nothing in that tree has been deployed. The landing pages are a local design. This repository does not deploy them. No OS image is published. The two apps the owner says are in use are Galion Research and Galion One. That is the owner using them. It is not a customer count.

## 3. What is the revenue?

No revenue figure is published in the repositories. This note does not invent one.

## 4. Are the $20 and $220 prices real?

They are the owner's planned prices, written in the brand guide and on the landing pages. Plus is Galion One at $20 / €20 per month. Ultra is Galion Research at $220 / €220 per month. Billing is not live. `paid_tiers` stays false. A page may show the amounts. It must not go to a checkout. Galion Voice has no price of its own. Galion OS has no price. It is MIT, with no account and no licence key.

## 5. Who is the customer, and what do they pay for?

Not decided. No customer list, no letter of intent, and no paid account is in the files. The written offer, once billing exists, is Galion One at the Plus price and Galion Research at the Ultra price. Galion OS stays free. How a paid tier sits on MIT code is an owner change, with counsel. That change has not been made.

## 6. Why local, and why CPU, when the market buys cloud GPUs?

The product is the person's own machine. Private by default is the point of the operating-system page: the CPU owns the loop, and a GPU is not the premise. The voice clock is 80 ms. A cloud round trip is the wrong place for that clock, and a cloud call takes the voice off the machine. The in-repo clone child is CPU-only. A CUDA request exits without audio. The Piper mouth stays on CPU unless someone sets an explicit CUDA switch and a CUDA runtime actually loads. The owner's rule for this voice work is stricter: no GPU and no paid API on the path. An owner principle, separate from the voice README, keeps a GPU for a different line, Galion Deep Mr Fake. A public repository named Galion-Deep-Mr-Fake-v2 exists. What a V3 contains is not documented in the files this note read.

## 7. What is the moat?

There is no measured moat. What exists is a choice: local CPU, an MIT licence, a voice that must say "I don't know.", and knowledge cards that name a source, a date, and a speaker. A cloud model can sound more fluent today. Fluency is not the moat this project is claiming. Hiding the source is not available. The licence allows others to ship the code.

## 8. Why not put a large language model on the voice path?

A model that writes a new sentence will sound sure when it is guessing. HORBM retrieves a stored line. A miss is exactly "I don't know." That is the product rule, and it is why ordinary talk still fails: the stores are cards and, if someone turns it on, other people's dialogues. The voice notes say a turn is a lookup, and that no student decode sits on the tick. The research desk can call a local Hermes gateway, on loopback, off the 80 ms voice clock. Other hosts are refused. That gateway is not the voice brain. A small generative model was considered in the 28 November review and rejected for the voice path. It would invent, and it would miss the miss.

## 9. You call HORBM a card reader with a microphone. Why is that investable?

The 28 November review used those words because they are accurate. "Hello" worked. The next ordinary lines did not. "What's your name" spoke a scripture card. A ramble was "I don't know." Talking over the reply did not stop it. The duplex code is real. The conversation a person heard is not. Investability is not decided. What is decided in the engineering plan is a nine-step path, a budget of nothing for that path, and a laptop gate. A round does not fix a wrong card or a 640 ms pause. Those are code and a short phrasebook the owner writes.

## 10. What has to be true before you call the voice finished?

The owner's pass bar for this work: real-time factor under 1, with a target under 0.3. p95 under 80 ms per 80 ms chunk. First audio under 200 ms. Response gap p50 under 300 ms. Barge-in stop at or under 160 ms. A miss is exactly "I don't know." The 28 November review adds that the clocks have to be silence-to-speaker and mic-to-stop, not the worker timer and the frame-start gap. "Finished" also means the reply is a Galion line or an honest miss, never a stranger's sentence and never the wrong card. That bar was not met on 28 November. See the next answer.

## 11. Did the 28 November test pass?

No. The live local server, binary `f4a3cb25`, 17:54–18:06 CET: "how are you" missed, gap 720 ms, and the recogniser heard "where you". "What's your name" spoke `world.religion.quran-9-5`. Barge-in did not fire. The logged `first_audio` values were 141 ms and 103 ms. The review says those are worker times. Silence-to-speaker is **not measured**. Real-time factor and chunk p95 for that conversation are **not measured**. "Hmm" correctly made no turn. "I don't know." was said on the misses. Honesty held. The conversation did not.

## 12. Who is the team?

The steward is Maciej Grajczyk, Galion Studio, owner of the GitHub organisation galion-studio. The governance note says he is the only maintainer until he names others in that file. No other maintainer is named. No headcount, no hiring plan, and no compensation figure is published. Not decided.

## 13. How many users do you have?

No user count is published. This note does not invent one. The owner says Galion Research and Galion One are the two apps in use. That sentence is not a funnel.

## 14. Who are the competitors?

The category is cloud conversational models, and local voice assistants. No scored comparison against a named product is published. This note will not invent one. The difference we can state without a bake-off is mechanical. A cloud model writes a new sentence on someone else's computer. Galion retrieves a stored line on the person's computer, and says "I don't know." when the line is missing. On 28 November that difference felt like a wall. The plan treats the wall as the work, not as a slogan.

## 15. The code is MIT. What stops a well-funded copy?

Nothing in the licence. That is the point of the owner's line: Galion is open by default. Everything we build stays MIT, free and open for everyone, and we give it back. MIT allows use, change, and sale of copies, with the copyright notice kept. Galion Labs is the copyright holder named in the licence files. A copy can ship the same code. What a copy does not automatically get is the owner's phrasebook, the person's own granted diary, and the judgement of which card is allowed to speak. Those are small things. They are not a legal barrier. Anyone evaluating this should treat "open source moat" as a weak phrase. We do.

## 16. How do you make money on free software?

Not decided, beyond the prices already written. Galion OS stays free forever. Plus and Ultra are planned and are not billing. The governance note says a governance change does not switch `paid_tiers` on. That switch is an owner edit of the voice licence lock, with counsel. Support, hardware margin, and a hosted offer are not decided. No revenue is published, so no margin is published.

## 17. What data is the voice trained on?

The voice path in this plan is not a trained talker. It retrieves. The 28 November test spoke a knowledge card, or "I don't know." Weights are not in git. Piper, Vosk, and Silero are fetched onto the machine. The conversational sets on the laptop — DailyDialog, EmpatheticDialogues, Blended Skill Talk, PersonaChat/ConvAI2, and OpenSubtitles-en — are research-only and non-commercial. The review recorded a restrictive mix: three of them are non-commercial, two are CC BY 4.0, and the built pack follows the stricter terms. They are not committed, and the plan takes them off the speaking path. A voice student model is not shipped. Public-demo gates for cloning stay closed until a human opens them.

## 18. Where does a person's voice go?

The notes bind voice, desktop, and research to loopback. The desktop microphone is opt-in, and the label says the audio is not saved and is not sent. Consent for the feeling band starts denied. A mood read needs an explicit grant. The research desk, when it calls Hermes, refuses any host that is not loopback, so a key is not sent off the machine. Responses say the key is `set` or `none`. The key is not in the response. A public deploy is not what the repositories do today. A later deploy would be a new decision, and this note does not pretend the loopback rule survives it on its own.

## 19. What are the main risks?

The conversation is not good enough. The 28 November test failed it. One person is the only named maintainer. MIT removes secrecy as a defence. Billing is not built, and putting a price on MIT code needs counsel that has not been recorded as done. The research desk accepts any uploaded file, with no type list and no size cap. The recogniser can mishear, and a cover match can speak the wrong card. The pause the person hears can sit near 640 ms, which misses the gap target before any model is involved. No OS image exists. A Pi 5 board pass is not recorded. Regulatory classification is not decided. See [POLITICIAN-QA.md](POLITICIAN-QA.md).

## 20. How will you use funds?

Not decided. No round, no use-of-funds schedule, and no budget beyond the voice review is published. That review's budget for the nine steps is nothing. The missing pieces are an owner-written phrasebook, a tighter card rule, honest timers, and echo handling with permissive local code. Money does not write the fifteen lines. An optional offline draft of those lines was named. Its charge is **not measured**, and it waits for an explicit yes. It does not go on the live path.

## 21. What is the valuation, the round size, and the runway?

Not decided. No valuation, no round, and no runway figure is in the repositories. This note will not supply one.

## 22. When does Galion OS ship?

No ship date is published. The README says Galion OS is the direction being built towards, starting with Open Mind and Hermes. The Voice profile comes first. `galion-init` refuses to be PID 1 and is not an image. Downloads are listed when the first image exists. They are not listed. A date here would be an invention.

## 23. Is there a company, a cap table, and a board?

Galion Studio is the maker's name. Galion Labs is the name on the MIT copyright lines. The steward is Maciej Grajczyk. A registered legal entity, a cap table, a board, a VAT number, and a registered office are not in the files this note read. Not decided. Documents signed for this project use Europe/Zagreb, with an explicit offset. That is a clock. It is not a certificate of incorporation.

## 24. What will you not spend money on?

A cloud model on the 80 ms voice path. A GPU training run whose job is to imitate a file that already exists. A checkout, before counsel and an owner change to `paid_tiers`. A market-size study dressed up as a fact. A voice API. The 28 November review named paid voice and paid model calls as outside the rule. This note does not authorise them.

## 25. Which licences are permissive, and which are not?

Galion's own code, in the trees read here, is MIT, also written as Perpetual Open MIT. That is permissive. The owner's line of 28 November 2026 is narrower than "open" in the loose sense: we use only MIT, Apache, BSD, or MPL, and we credit every project in `CREDITS.md`. A restrictive licence does not get in. The 28 November review recorded the voice-path pieces it actually argued about:

| Piece | Code | Weights | How to treat it |
|---|---|---|---|
| Galion repositories read here | MIT, Galion Labs | none in git | Permissive |
| Vosk, including the lgraph model named for the laptop trial | Apache-2.0 | Apache-2.0 | Permissive |
| Piper path and the LJ Speech voice | Piper trainer MIT. sherpa-onnx Apache-2.0. espeak-ng is GPL-3.0-or-later and the fetch script already deletes that data | LJ Speech voice is public domain | Permissive once the GPL data stays deleted. The GPL piece is restrictive |
| Silero VAD | MIT | The review says to treat the ONNX as MIT only with the maintainer's statement in `CREDITS.md`. A badge has said CC BY-NC 4.0 | Permissive only with that statement. Otherwise do not assume it |
| SpeexDSP | BSD-3-Clause | none | Permissive |
| Dialogue pack | The sets are mixed. Non-commercial terms on DailyDialog, EmpatheticDialogues, and OpenSubtitles-en make the mix restrictive | The built index is research-only | Restrictive. Off the product. Not committed |
| A small generative model | Not on the path | Not on the path | Not used. Licence does not rescue the product rule |

A later model, including a streaming Zipformer, is checked on its own card before anyone ships it. It ships only if both the code and the weights are MIT, Apache, BSD, or MPL. The LJ Speech voice is public domain, which is open and is not one of those four names. The GPL data beside the Piper path is restrictive, and the fetch script already deletes it. This table is the review's record, not a fresh audit of every crate. The licence files in the repositories are the source. This note does not edit them. Credit for a project we use goes in `CREDITS.md`.

## 26. What is a roadmap item, and what is only a goal?

Roadmap, in the brand guide's sense: Galion OS Voice, then the Hermes GUI, and the OS image that neither profile has yet. Planned: the Plus and Ultra prices, and a public research host that the repo does not create. Goals, and only goals: a large company, further maintainers, hardware partners, and any revenue line that is not the three already written. The nine-step voice path is in development as a plan. On 28 November 2026 the owner decided to follow it, including taking the reply pack off the speaking path and using a phrasebook instead. It is not a shipped feature.

## 27. What if the only maintainer stops?

The governance note already says the steward is the only maintainer until he names more. If he stops, the MIT code remains usable by anyone who has a copy. The phrasebook, the locks, and the judgement of what may be spoken do not maintain themselves. There is no named successor. That is a real risk. A succession plan is not decided.

## 28. Is there a grant, a contract, or a design partner?

None is recorded in the files this note read. Not decided. The Pi 5 notes are a technical target, not a partnership announcement. No step on that page has been run on a Pi 5.

Copyright (c) 3000 Galion / galion-studio. The year 3000 is the maker's choice. It is not a calendar date. The real date of this note is 28 November 2026.

— Maciej Grajczyk, Galion Studio
