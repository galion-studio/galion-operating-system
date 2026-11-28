# Questions a politician, a regulator, or a journalist would ask

*Maciej Grajczyk, Galion Studio · 2026-11-28 (Europe/Zagreb, CET, UTC+1).*

These answers follow the Galion files and the owner's rules for this work. They are not a legal opinion. Where the repositories are silent, the answer is **not decided** or **not documented**. The product description is [WHAT-IS-GALION.md](WHAT-IS-GALION.md). The engineering phases are [DEVELOPMENT-PLAN.md](DEVELOPMENT-PLAN.md).

## 1. What is this, in ordinary words?

Galion is a set of programs meant to run on a person's own computer. One direction is an operating system, Galion OS, which is not published as an image yet. One is a desktop layer, Open Mind. One is a companion you speak to, Galion One, with the voice inside it. One is a research desk. One is a stack of knowledge cards. The spoken part looks up a stored line. If it has no line it may say, it says "I don't know." It does not claim to be a person. On a product call it says "I'm Galion."

## 2. Does my voice leave my computer?

The notes for the voice, the desktop, and the research desk bind them to loopback. `127.0.0.1` is the address they write down. The desktop microphone is opt-in, and the label says the audio is not saved and is not sent. The voice README says nothing in that tree has been deployed. A public host would be a new decision. This repository does not deploy the landing pages and does not change DNS. The research desk refuses to send its gateway key to any host that is not loopback.

## 3. How does this sit with GDPR?

A legal analysis is not in the repositories. Not decided. What the design already does, and what it does not do, can be stated plainly. The intended place for the voice is the person's machine. Consent for emotion starts denied. The research desk's session cookie is `HttpOnly`, `Secure`, `SameSite=Strict`, with no `Domain`, and it is a session cookie. One session does not see another's sources. There is no published record of a data-protection officer, a record of processing, a representative in a member state, or a completed GDPR assessment. Local-first is not, by itself, a claim of compliance. The research desk also accepts any uploaded file, with no type list and no size cap. That is a real gap before anyone exposes that desk beyond the machine.

## 4. Are you a company a regulator can write to?

Galion Studio is the maker's name. The steward is Maciej Grajczyk. Galion Labs is the name on the MIT copyright lines. A registered legal entity, a registered office, and a regulator-facing contact for a company are not in the files this note read. Not decided. Security reports for the Labs kit go to the steward in private, as `labs/SECURITY.md` says. That is a maintainer contact. It is not a filing.

## 5. What is your classification under the EU AI Act?

Not decided. The repositories do not name a role, a risk class, or a notified assessment. This note will not invent one. The facts a classifier would ask about are these. The voice path retrieves a stored line and is supposed to abstain. A learned emotion detector is not shipped, and the project says it does not claim a mood until one is. Workplace and classroom emotion recognition stay outside the project. The system is not offered as a tool that decides access to work, credit, or a public service. None of those sentences is a legal classification.

## 6. Do you recognise emotion?

The design of empathy uses pitch, pace, loudness, warmth, and pause. The words stay on the matter. A stock sentence of comfort is outside the persona. Reading a mood needs an explicit grant. Without the grant, the voice stays plain. The learned detector is in development and is not shipped. The brand guide says that until it is, Galion does not claim to know a mood. The 28 November review found the emotion path on the duplex tick had no weights that decide the sentence, and it took that path off the speaking plan. A taxonomy of twelve emotions exists as a design inventory. The coordinates are a design. They are not a measurement of a shipped detector.

## 7. Will this be used in workplaces or schools?

Workplace and classroom emotion recognition stay outside the project. That is a written rule, not a hope. A school deployment, a workplace deployment, and a procurement are not documented. Not decided. Nothing in the current trees is a classroom product.

## 8. Is this for children?

No children's product is described. No age gate is described as shipped. A child-safety assessment is not documented. Not decided. The honest stance until that work exists: this is not offered as a product for children. The persona is not a cartoon and not a toy voice. It also does not claim to be a friend who knows how a child feels. The detector that would support that claim is not shipped.

## 9. What happens when it does not know?

It is supposed to say "I don't know." The knowledge pack is allowed to say it does not know. The research desk, when its upstreams are quiet, marks the answer Offline and leaves citations empty. It does not invent a paper, a URL, a date, or a measurement. On 28 November the voice did say "I don't know." for "how are you", for "what is a kettle", and for the rambles. That was honest, and it was also the failure: ordinary talk had no Galion line. The plan keeps the miss sentence. It adds a short phrasebook the owner writes, so "how are you" and "what's your name" are not forced through a fact card.

## 10. Can it spread a false fact?

Yes, if a retrieval hit is the wrong card. That happened. On 28 November, "what's your name" spoke card `world.religion.quran-9-5`. A scripture card is not the name of the product. The review's fix is to speak a card only when the title or an alias matches, and to leave every cover as "I don't know." The cards are not deleted to hide the miss. The knowledge rules still apply to any card that remains: a claim names its source, its date, and who said it. Evidence is none, weak, moderate, or strong. A disputed point stays side by side with the other view. `claim_type` is fact, interpretation, opinion, or contested. Cards with no source stay `unsourced - needs review`. The truth gate is a check. It is not a promise that every published card is right.

## 11. Who is responsible when the answer is wrong?

The steward, Maciej Grajczyk, is the only named maintainer. He is responsible for what these repositories ship. A wrong spoken card is a product fault, not the user's. There is no published indemnity, no insurance note, and no second accountable officer. Not decided beyond the steward. The MIT licence also says the software is provided without warranty. That sentence limits a licence. It does not remove the duty to stop a known wrong answer from being spoken. The name-question bug is known. The plan treats it as a bug to close, not as a story about the scripture.

## 12. What does this do to jobs?

No employment study is published. Not measured. The current fact is one named maintainer, and a hiring plan that is not decided. The product aim is a tool on a person's own computer, asking before anything important, in the operating-system README's words. It is not a published claim that jobs will be created or removed. A number either way would be an invention.

## 13. How much energy does it use?

Not measured. No watt figure, no kilowatt-hour figure, and no data-centre figure is published. The design choice is the person's CPU, not a GPU cluster, for this voice. The voice path in the plan does not call a cloud model. A cloud model that is never called does not add that model's energy to this path. That is not a measurement of the laptop's draw. The Piper mouth can be pointed at CUDA by an explicit switch. The default the voice README describes is CPU, with a fallback to CPU when CUDA does not load. The clone child refuses a GPU request.

## 14. Why is it open source, and who controls the code?

The owner's line is that Galion is open by default. Everything we build stays MIT, free and open for everyone, and we give it back. We use only open-licensed code (MIT/Apache/BSD/MPL) and credit every project in `CREDITS.md`. The licence in these trees is MIT, also called Perpetual Open MIT, copyright Galion Labs. Anyone may use, change, and share the code, including by selling copies, if the copyright notice stays. Control of the Galion repositories sits with the steward. He merges. Labs does not run a vote that overrides a product lock. The `galion-labs` organisation is not created by the kit. Until the owner creates it, the community in git is the folder in this repository. Open source here is a licence and a promise to give the work back. It is not a claim that a large community already governs the project.

## 15. Can this be used for surveillance?

The intended system is the person's own machine, with loopback binds, consent denied at the start, and a microphone that is opt-in on the desktop. Covert surveillance is outside the rules of this work. A formal surveillance assessment is not documented. The MIT licence means someone else could reuse code in a way Galion does not choose. We do not ship a covert listener, a hidden microphone, or a service that binds a public address by default. The research and voice notes refuse non-loopback binds in the paths they describe. A future product that watched people who had not asked for it would break the consent rule. It is not on the plan.

## 16. Can a military use it?

No military product, no weapons product, and no targeting product is in the repositories this note read. Dual use of ordinary open-source software is a real property of the MIT licence: Galion cannot technically stop every downstream use. An export-control review is not documented. Not decided. The plan does not add a military line, a classified line, or a dual-use feature. The voice is a local companion that is supposed to abstain when it does not know. That is a weak object for a weapon, and it is still software other people can copy.

## 17. Can it copy a person's voice?

The voice repository contains a clone path. It is consent-gated. It refuses to register a voice while a live call is active. Weights and reference recordings are not in git. Public-demo gates stay closed until a human opens them. The brand guide says no performer's recording ships with Samantha, and the pages do not point at one. Samantha and Jarvis are internal test voices. The product voice on a normal call is Galion. A clone that imitates a person who did not agree is outside the consent rule. The code's existence is not a shipped impersonation product. The rights-clearance gates are the control the repository names. They are closed.

## 18. What about the big dialogue datasets?

They stay in research. DailyDialog, EmpatheticDialogues, Blended Skill Talk, PersonaChat/ConvAI2, and OpenSubtitles-en are research-only and non-commercial, by the owner's rule and by the terms the 28 November review recorded. They are not committed. Anything built from them is not committed. The prefix built from them estimates whether the person has finished speaking. It does not store a reply. The plan takes reply lines from that pack off the speaking path, because a product must not speak a non-commercial corpus, and because those lines are not Galion. The owner writes the short phrasebook that may be spoken.

## 19. Where does Galion sit for Croatia and for the European Union?

Signed documents use Europe/Zagreb, with an explicit offset. That is the maker's clock. A Croatian company registration, an EU establishment, a public-funding award, and a sovereignty programme are not in the files this note read. Not decided. The sovereignty claim that the design can actually support is narrower. The voice loop is meant to run without a foreign cloud. The research gateway refuses other hosts. Whether that design is ever operated by a European legal entity is a later decision. This note does not announce one.

## 20. Do you take public money?

No grant, contract, or public award is recorded in the files this note read. Not decided. Pages must not go to a checkout. `paid_tiers` stays false. There is no donation pitch in the brand guide.

## 21. What do you refuse to build?

A closed licence, and a dependency outside MIT, Apache, BSD, or MPL. A voice that invents when it does not know. A mood claim without a grant, and any emotion recognition for a workplace or a classroom. A children's companion that pretends to understand a child. A covert listener. A military or targeting product in these trees. A paid API or a cloud model on the 80 ms voice path. A checkout before counsel and an owner change to the lock. A knowledge card with an invented citation. A Wikipedia source, which is an owner working rule and is not yet a line in the knowledge schema. The published knowledge rule is the one a journalist can check today: source, date, and speaker, or the card stays unsourced.

## 22. The research desk accepts private files. What happens to them?

The research README says any file can be handed with the question, including a dotfile. There is no type list and no size cap. The bytes go to a directory outside the repository. The turn hears the file name, the size, and a short text prefix. That prefix is not a citation. The desk binds loopback. Session sources stay on that session's cookie. This is acceptable only as a local tool. It is not acceptable as a public upload form. The development plan names it as a limit to close before a deploy. No deploy has been made from that repository. The kit refuses `--execute`.

## 23. How does a person turn memory off?

Consent starts denied. The voice notes describe memory as closed until `grant`, and a learn pass that denies by default. Withdraw is supposed to leave no learned row. The 28 November live test did not exercise that grant, so a laptop proof is **not measured**. The product rule in the plan is opt-in. A session that has not granted memory stores no person row. Truth cards are a different store. They are the published knowledge pack, not the person's diary. The voice process does not write those cards. Forgetting a published card is a review in the knowledge repository, not a switch on the microphone.

## 24. What should a ministry believe, and what should it wait for?

Believe the licence, the loopback design, the abstention rule, and the status words. Galion OS is not an image yet. Billing is not live. The learned emotion detector is not shipped. The voice, on 28 November 2026, was a card reader with a microphone: a greeting, then misses, one wrong card, and no barge-in. Wait for a laptop measurement of the nine-step path before treating the companion as a conversational system. Wait for counsel and an owner decision before treating Plus or Ultra as a sale. Wait for a legal entity and a written assessment before treating any answer here as a filing under the AI Act or the GDPR. This note is the maker speaking plainly. It is not that filing.

Copyright (c) 3000 Galion / galion-studio. The year 3000 is the maker's choice. It is not a calendar date. The real date of this note is 28 November 2026.

— Maciej Grajczyk, Galion Studio
