# Founder shipping, the swarm trap, and the kill list

*Hard-truth research for Maciej Grajczyk, Galion Studio. Written 22 December 2026 (UTC). Agent 2 of the hard-truth set. This file is a reading of repositories and public sources. It is not a laptop measurement.*

Galion is open by default. Everything Galion builds stays MIT, free and open, and every open project Galion uses is credited.

This report answers one question: why eight weeks of swarm work produced a large public surface and zero products a stranger can download, install in two minutes, and use reliably. The owner asked for the hard truth. The hard truth is below.

## How this file was made

Point zero was the company set in this repository: `README.md`, `docs/company/WHAT-IS-GALION.md`, `docs/company/THE-WORLD.md`, `docs/company/DEVELOPMENT-PLAN.md`, `docs/company/INVESTOR-QA.md`, and `docs/company/POLITICIAN-QA.md`. Those pages already say Galion is not there yet. This file does not soften that.

Live GitHub facts were read on 22 December 2026 from the `galion-studio` organisation: repository search, open pull requests, releases, default-branch READMEs, and the `galion-knowledge` git tree at `f1a91ae63a0953ee294539604766dc879e1ff00c`.

The owner laptop (`G:\galion`, Windows + WSL Ubuntu, i7-13620H, RTX 4060 8GB) was **not** inspected from this cloud VM. Disk figures, burnout, and the 16-hour-day claim below are the owner's verified live-state brief of 22 December 2026 CET. They were not remeasured here. Cloud-VM compile times, if any existed, would not be results. None were taken.

A Parallel deep-research job could not be started: `parallel-cli` installed, then reported `authenticated: false`. Public pages were read with ordinary web fetch. Every outside claim is cited.

No test, benchmark, or server was run on this VM.

## The hard truth in one page

A stranger cannot finish a Galion product today.

- [Galion OS](https://github.com/galion-studio/galion-operating-system) says downloads wait until the first image exists. `galion-init` refuses to be PID 1. It is not an image.
- [Galion Voice](https://github.com/galion-studio/galion-one-voice) says nothing in that tree has been deployed. The GitHub release `v2.0.0` exists and has **zero** downloadable assets.
- [Obsidian Open Mind](https://github.com/galion-studio/obsidian-open-mind) has an empty releases list. Stack rows are `staged` or `planned`. The README test is that nothing is live.
- [Galion Knowledge](https://github.com/galion-studio/galion-knowledge) has an empty releases list. The README still tells a reader to merge sibling drafts and not to deploy.
- [Galion Research](https://github.com/galion-studio/hermes-research) says no GitHub Release is published, the desk is not deployed, and the deploy kit refuses `--execute`.

The organisation holds **55** repositories. **15** are public. **40** are private. **0** are archived. Combined stars on the 55: **2**, both on 2018 drop-plugin repositories. The five product trees above have **0** stars and **0** forks.

Open pull requests across the organisation: **45**. Split: 25 in `galion-one-voice`, 17 in `obsidian-open-mind`, 1 in `galion-knowledge`, 2 Dependabot in `hermes-research`, 0 in `galion-operating-system`. That matches the owner's brief.

The five living product repositories last received a default-branch commit between 21 November and 10 December 2026. Since 29 November the only later product-org push in this reading is `hermes-research` on 10 December, and its two open pull requests are Dependabot bumps. The swarm stopped. The products did not ship.

The 28 November laptop conversation is still the last honest voice result in the company docs: a card reader with a microphone. "What's your name" spoke `world.religion.quran-9-5`. Barge-in did not fire. The phrasebook fix for that class of bug is still an open pull request whose body says `laptop gate not run`.

That is the whole picture. More repositories, more pull requests, more research files, and more brand films did not create a stranger install.

## 1. Why swarms produced 55 repos and 0 finished products

### The failure mode

A swarm is good at producing artifacts that look like progress: a branch, a pull request, a Markdown plan, a crate, a page, a diagram. A finished product is a different object. It is one binary or one archive, one README a stranger can follow, one smoke check on the owner's laptop, and a loop that still works after the founder walks away.

Those two objects were scored as if they were the same. They are not.

The company docs already record the split. `WHAT-IS-GALION.md` says the two apps the owner uses are Galion Research and Galion One. That is the owner using them. It is not a customer count, and it is not a stranger install. `INVESTOR-QA.md` says a person can build and run the public trees on their own machine. Building from source on a machine that already has the models, the WSL guest, and the owner's paths is the owner's loop. A stranger does not have that loop.

The swarm then filled the gap with volume:

| What the swarm can inflate | What only the owner can pay |
| --- | --- |
| Pull-request count | Merge, or close, on a laptop that actually runs the binary |
| Doc count | A README that matches the binary a stranger downloads |
| Prototype count | One installer, one smoke check, one demo that survives a reboot |
| Research-report count | A decision to stop writing reports |
| Brand and boot films | A product that starts without the film |

DORA's 2025 report names the organisational version of this: AI is an amplifier. It magnifies the strengths of a system that already ships, and the dysfunctions of a system that does not. Higher AI adoption in that survey sat with higher delivery throughput **and** higher delivery instability. Ninety percent of respondents used AI; more than 80 percent believed it raised productivity; 30 percent reported little or no trust in AI-generated code. ([DORA 2025 State of AI-assisted Software Development](https://services.google.com/fh/files/misc/2025_state_of_ai_assisted_software_development.pdf); [DORA 2025 report page](https://dora.dev/research/2025/dora-report/))

Galion's version is sharper, because the reviewer and the only maintainer are the same person. `INVESTOR-QA.md` and `labs/GOVERNANCE.md` already say Maciej Grajczyk is the only named maintainer. Every swarm pull request lands on that one person. Forty-five open pull requests are 45 unpaid review debts.

DORA's March 2026 note on the same research is the verification tax: time saved writing is often spent auditing. A large generated change raises the author's throughput and the reviewer's load. ([Balancing AI tensions](https://dora.dev/insights/balancing-ai-tensions/)) A solo founder is both author and reviewer. The swarm writes. The founder still has to hear the voice, open the installer, and decide.

METR's early-2025 randomised trial is a warning against treating "the agent produced a lot" as speed. Sixteen experienced open-source developers completed 246 tasks. They forecast a 24 percent speedup. Allowing early-2025 AI tools made tasks take 19 percent longer. ([METR paper, arXiv:2507.09089](https://arxiv.org/abs/2507.09089)) METR's February 2026 update says later data are too biased to quote as a new speedup, because many developers refused to work without AI. ([METR uplift update, 24 February 2026](https://metr.org/blog/2026-02-24-uplift-update/)) Neither paper measured Galion. Both papers kill the idea that swarm output is self-proving.

### What the 45 open pull requests actually are

`galion-one-voice` holds 25 open pull requests, all authored as `galion-studio`, created between 17 November and 28 November 2026. They include:

- Four HORBM ranker research notes (`#398`–`#401`).
- Three "HORBM 100% plan" documents (`#394`–`#396`).
- Older retrieval and brain-phase branches (`#251`, `#253`, `#257`, `#259`).
- Emotion-dataset and hardware-detect branches (`#182`, `#183`).
- A synthetic-voice design (`#273`).
- The three 28 November branches that actually touch the failed conversation: `#417` hands-free mic and owner test page, `#418` phrasebook identity and one card sentence, `#419` laptop deploy script and duplex docs.

`#417`, `#418`, and `#419` each open with the same sentence: `laptop gate not run`. `#418` is mergeable and still open. Its body says cloud tests were not laptop results. The identity bug the company docs treat as a known fault is sitting in an unmerged branch, unverified on the laptop, 24 days later.

`obsidian-open-mind` holds 17 open pull requests. Ten are Dependabot bumps from 22–29 November. Seven are human/swarm branches from 27 October to 19 November, including a VPS-off Hermes snapshot (`#14`), an MCP stack (`#15`), memory integration (`#16`), a teaching sandbox (`#17`), a secrets-guard gitignore (`#28`), a staging footer (`#119`), and a hermes-rs hardening branch (`#121`). The desktop README still says the planned 31 October 2026 signed release was not cut.

`galion-knowledge` holds one open pull request, `#55`, opened 27 November, whose own body says `gate` is red because a core digest is stale.

`hermes-research` holds two Dependabot pull requests.

`galion-operating-system` holds zero open pull requests. The last default-branch commit in this reading is 28 November 2026, merge of `#95`, a loopback status page.

The pattern is not "the swarm failed to write code." The pattern is "the swarm wrote more work than one tired owner can verify, then the queue froze."

### Why strategy docs, investor Q&A, and side demos won the calendar

`THE-WORLD.md` says: first make it work, then make it beautiful. If it is not needed, it should not exist.

The calendar did the reverse.

On 28 November 2026 this repository recorded five company pages: what Galion is, the world, the development plan, investor questions, and politician questions. Those pages are honest. They also arrived on the same day the laptop heard a broken conversation. Honesty in a Q&A file does not repair a wrong card.

This repository also holds boot films, a brand archive of earlier studio sites, cinematic Plymouth frames, a loopback status page, Pi 5 notes whose board fields are empty, and swarm-8 / swarm-9 plans. The brand-archive index records boot animations copied on 1 November and cinematic boot files dated 21 November. The OS README still says the image is not ready.

The owner's brief lists the same class of work: 5 company strategy/Q&A docs, investor Q&A, politician Q&A, boot animations, brand archive, status page, VR Neural Atlas, 26-part swarm plans, and dozens of research reports, while core user loops stayed broken. This VM did not find a VR Neural Atlas tree in `galion-operating-system`. The rest of that list is visible in this repository or in the GitHub organisation. The laptop folder census in the brief — 570.67 GiB across 59 top-level folders on `G:\galion`, 369 GiB free on G:, 20 GiB free on C: — was not remeasured here.

This is the classic solo-founder trap, and AI makes it cheaper to stay inside it.

Greg Ross-Munro describes a founder with a huge generated codebase, landing pages, personas, and social accounts, and no user. The missing steps are still the old ones: show a small thing to a real person, watch what they do, throw work away. Those steps did not get faster. ([The Million-Line MVP](https://gregrossmunro.com/the-million-line-mvp/), 22 May 2026)

Daniel Grant describes the same dopamine: the agent hands over a whole blurry picture, the picture feels like weeks of work, and the urge becomes more features instead of focus. He ended with a generated codebase he could not maintain. ([Always Building, Never Shipping](https://danielgrant.co/posts/always-building-never-shipping), 5 March 2026)

Paul Graham's rule is still the right one: get something in front of users as soon as it has a quantum of utility. Perfectionism is often an excuse for procrastination. ([Do Things that Don't Scale](https://paulgraham.com/ds.html)) Y Combinator's shipping note says the same: work toward a v0, the least amount of work that lets a stranger say what they think. ([The Art of Shipping Early and Often](https://www.ycombinator.com/blog/tips-ship-early-and-often/))

Galion inverted that order. The v0 never left the laptop. The investor answers, the politician answers, the OS direction, the boot film, and the 26-part plans did.

A status page for services that a stranger cannot install is a dashboard for an empty room. A cinematic boot for an OS that is not an image is a film of a product that does not exist. An investor Q&A that correctly says there is no revenue, no user count, and no ship date is useful once. Writing the surrounding company mythology while the stranger test fails is how a solo founder stays busy and stays unfinished.

### The 55-repo number, corrected

The brief said "55 public repos." GitHub search on 22 December 2026 returned 55 repositories under `galion-studio`. Visibility in that payload: **15 public, 40 private**. The public set is:

`.github`, `Corpus-Nova`, `Galion-Deep-Mr-Fake-v2`, `Teglenica-TSO-36`, `cargen`, `community`, `forge`, `galion-knowledge`, `galion-marine`, `galion-one-voice`, `galion-operating-system`, `galion-studio`, `galion-universal-downloader`, `hermes-research`, `obsidian-open-mind`.

Seven repositories were pushed on or after 20 November 2026: `hermes-research`, `obsidian-open-mind`, `galion-one-voice`, `galion-knowledge`, `galion-operating-system`, `.github`, `galion-studio`. That matches the brief's "7 active since Nov 20."

The other 48 are older studio sites, client sites, backups, language experiments, and 2018 plugins. They are not the current product. They still cost attention, disk, and the feeling that Galion is a large organisation. `galion-platform` alone is 709,475 KB in GitHub's size field. That size is GitHub's repository size, not a laptop measurement.

Zero archived repositories means nothing has been declared dead. A kill list that never archives is a museum.

### The card-count number, corrected

The brief described Galion Knowledge as "4,200 sourced offline cards." That figure was **not** found in the knowledge README, the truth-gate report, or the company pages read for this file.

What was counted:

| Count | Number | Source |
| --- | ---: | --- |
| JSON files under `v2/data/cards` and `v2/shards/*/cards` | 2,201 | Git tree of `galion-knowledge` `master` at `f1a91ae6`, 22 December 2026. Tree not truncated. |
| of which `v2/data/cards/world` | 1,934 | same tree |
| of which `v2/data/cards/horbm` | 107 | same tree |
| of which shard cards | 160 | same tree: first-aid 57, history-primary-documents 52, physics-engineering 51 |
| Deep-dive count at knowledge commit `761a7f22` | 1,506 | `docs/deep-dive/horbm.md` in this repository: 90 HORBM + 1,416 world |
| Truth-gate report committed in the knowledge tree | 436 cards, 0 hard failures, 214 warnings | `v2/docs/truth-gate-report.md`, generated 18 November 2026 |
| Core-pack target | 50,000 to 200,000 | `v2/docs/CORE_PACK.md` and `v2/docs/MEMORY_STACK.md`. Those files say the band is a target, not a count of cards that exist. |

2,201 is a file count. It is not a sourced-card census. The committed truth-gate report is stale against the current tree. A laptop folder on `G:\galion` may hold more cards than GitHub. That laptop count is **not measured** here. Until someone counts sourced cards on the laptop and regenerates the truth-gate report, "4,200 sourced offline cards" is an unverified claim.

`MEMORY_STACK.md` also records a 200,000-card latency table. The corpus in that table is **generated** cards, not the knowledge pack, and the machine named there is an Intel Xeon with 4 logical CPUs. Those microseconds are not laptop results and are not a ship proof.

## 2. Freeze / kill / merge / ship matrix

Verdicts use only these labels: `SHIP NOW`, `FREEZE 30-90 DAYS`, `ARCHIVE / KILL`, `CLOSE STALE PRs`.

`SHIP NOW` means: this is the one surface allowed to consume the next 30 days, and only after the owner approves the recommendation in section 5. Nothing in the current trees already passes the stranger test. `SHIP NOW` is a work order, not a claim that a download exists.

### Living product repositories

| Item | Verdict | Hard-truth reason |
| --- | --- | --- |
| `galion-knowledge` | `SHIP NOW` | It is the only living tree whose useful artifact can be a static pack plus a small reader, with no microphone, no OS image, and no 80 ms clock. |
| `galion-one-voice` | `FREEZE 30-90 DAYS` | The 28 November laptop test failed the conversation, 25 pull requests are open, the release has no assets, and the identity fix still says the laptop gate was not run. |
| `obsidian-open-mind` | `FREEZE 30-90 DAYS` | 75 workspace packages, empty releases, stack rows staged or planned, and a desktop that does not start Galion One, Hermes, or memory. |
| `galion-operating-system` | `FREEZE 30-90 DAYS` | The README says the image is not ready, `galion-init` is not PID 1, and Pi 5 board fields are empty. An OS is a later container, not a first ship. |
| `hermes-research` | `FREEZE 30-90 DAYS` | The desk runs with `npm start` on loopback, has no GitHub Release, refuses deploy `--execute`, accepts any upload with no type list or size cap, and does not load the knowledge cards. |

### Open pull-request clusters

| Cluster | Verdict | Hard-truth reason |
| --- | --- | --- |
| `galion-one-voice` `#398`–`#401` ranker research docs | `CLOSE STALE PRs` | Four research notes do not make the laptop speak a true line. |
| `galion-one-voice` `#394`–`#396` HORBM 100% plans | `CLOSE STALE PRs` | A 100% plan is a document. The 28 November conversation was not 100%. |
| `galion-one-voice` `#251` `#253` `#257` `#259` `#279` older HORBM phases | `CLOSE STALE PRs` | Main has moved; these branches are November retrieval archaeology. |
| `galion-one-voice` `#182` emotion dataset, `#183` hardware detect, `#273` Aria design | `CLOSE STALE PRs` | Emotion is not shipped, hardware detect is not a stranger install, and a new synthetic voice is a new product. |
| `galion-one-voice` `#322`–`#326` gates, soak, bus, comments | `CLOSE STALE PRs` | Gate honesty matters after a conversation works. It is not the next 30 days. |
| `galion-one-voice` `#386` `#390` learn-pack and retraction | `CLOSE STALE PRs` | Learning is the Next phase in `DEVELOPMENT-PLAN.md`. The Now conversation still fails. |
| `galion-one-voice` `#417` `#418` `#419` | `FREEZE 30-90 DAYS` | These three are the only voice branches that touch the failed loop. Keep the branches. Do not merge them until a laptop run exists. Do not add a 26th voice pull request. |
| `obsidian-open-mind` `#14`–`#17` `#28` `#119` `#121` | `CLOSE STALE PRs` | October–November stack work on a desktop whose own test is that nothing is live. |
| `obsidian-open-mind` Dependabot `#128`–`#138` | `CLOSE STALE PRs` | Ten dependency bumps on a frozen workspace are review debt. Re-open Dependabot after the freeze. |
| `galion-knowledge` `#55` | `CLOSE STALE PRs` | The body says the digest gate is red. A red digest is not a ship. Re-file after the pack is counted and gated. |
| `hermes-research` `#42` `#45` Dependabot | `CLOSE STALE PRs` | Two bumps on a frozen desk. |

Closing a stale pull request does not delete the branch. Git history stays. The owner's merge rule stays: this report does not merge anything.

### Side products, archives, and organisation clutter

| Item | Verdict | Hard-truth reason |
| --- | --- | --- |
| Company Q&A and strategy pages already in `docs/company/` | `FREEZE 30-90 DAYS` | They already tell the truth. Rewriting them is another week without a download. |
| Further swarm research reports after this hard-truth set | `ARCHIVE / KILL` | Another report does not install. This file exists because the owner asked for the diagnosis. |
| Boot animations, cinematic Plymouth, Lottie playback | `FREEZE 30-90 DAYS` | A boot film for an unpublished image is decoration. |
| Brand archive of 2025 studio sites | `FREEZE 30-90 DAYS` | History can sit on disk. Expanding it is not a product. |
| Loopback status page `galion-status` | `FREEZE 30-90 DAYS` | Useful to the owner. Invisible to a stranger who has no services. |
| VR Neural Atlas / 3D viewers | `ARCHIVE / KILL` | A viewer is a demo. The brief lists it among work produced while core loops stayed broken. |
| 26-part swarm plans | `ARCHIVE / KILL` | A plan that launches more agents recreates the 45-PR queue. |
| Pi 5 image work | `FREEZE 30-90 DAYS` | `docs/PI5.md` has empty board fields. No board pass is a result. |
| Galion Labs kit and `galion-labs` org creation | `FREEZE 30-90 DAYS` | A community folder is not a maintainer. |
| Landing pages in `site/` | `FREEZE 30-90 DAYS` | The OS repo does not deploy them. A page with planned prices is not a product. |
| Plus / Ultra billing | `FREEZE 30-90 DAYS` | `paid_tiers` stays false. A checkout before a working free product is theatre. |
| `galion-studio` org profile | `FREEZE 30-90 DAYS` | The profile advertises products a stranger cannot download. |
| `.github` org profile repo | `FREEZE 30-90 DAYS` | Same. |
| `community` public notes | `FREEZE 30-90 DAYS` | Notes are not the ship. |
| `Corpus-Nova` | `FREEZE 30-90 DAYS` | A 3D body explorer is a second product. |
| `cargen` / Forge | `FREEZE 30-90 DAYS` | A car-physics prompt is a second company. Empty releases list on 22 December 2026. |
| `galion-universal-downloader` | `ARCHIVE / KILL` | A downloader is unrelated to the voice, the cards, or the OS loop. |
| `galion-marine`, `Teglenica-TSO-36` | `ARCHIVE / KILL` | Side repositories with no role in the stranger test. |
| `Galion-Deep-Mr-Fake-v2` | `ARCHIVE / KILL` | A separate GPU line. The voice plan forbids a GPU on the 80 ms path. |
| `forge` | `ARCHIVE / KILL` | Empty of a stranger product. |
| Private client sites (`adriatic-padel`, `maivirtue`, `slaviknomad`, `tactical-belts`, `tactical-belts-pro`, `villapenava`, `galion-tulu`, `merlin-element`, showcases) | `ARCHIVE / KILL` | Client and old-brand work. They inflate the 55. |
| Private old platform (`galion-platform`, `galion-app`, `galion-backend`, `galion-docs`, `nexuslang`, `nexuslang-v2`, `voice-backend`, `galion-console`, `galion-workspace3d`, portals, MCP servers) | `ARCHIVE / KILL` | Previous generations. Keep a copy. Stop treating them as living Galion. |
| `hermes-pod-backup`, `galion-vault`, `galion-infrastructure` | `FREEZE 30-90 DAYS` | Private operational leftovers. Do not expand them. Do not publish them. |
| 2018–2024 leftovers (`xDrop`, `xDrops`, `TestDrop`, `SentiaLink`, `cp`, `mmee`, `merlin`, `merlinelement`) | `ARCHIVE / KILL` | Pre-Galion history. Two of them hold the organisation's only stars. |

`ARCHIVE / KILL` here means: stop all work, mark the GitHub repository archived when the owner chooses, and take it off the laptop working set. This agent does not archive repositories.

## 3. What "finished" means: the 2-minute stranger test

A Galion release is finished only when a stranger who has never seen `G:\galion` can do all of the following.

1. **Find one download.** A GitHub Release asset, or one zip/binary linked from the README. A tag with zero assets fails. A README that says `cargo build` or `npm install` as the only path fails the two-minute clock.
2. **Install in two minutes on a clean machine of the supported class.** For the first ship, the supported class is a Windows laptop with WSL Ubuntu, or a Linux x86-64 machine. The stranger does not clone five repositories. The stranger does not edit `LOCKS.toml`. The stranger does not fetch a research dialogue pack.
3. **Start with one command or one double-click.** No "first start these four loopback ports." No babysitting `127.0.0.1:7881`, `:18181`, `:8787`, `:3015`, and `:7790` as a set.
4. **Use the core loop without the owner.** For Knowledge: open a card, read the claim, see the source, the date, and the speaker, and see an honest unknown where the pack has none. For Voice, later: speak, hear a Galion line or exactly "I don't know.", and interrupt the reply. For OS, later: boot an image.
5. **Read a README that matches the binary.** Status words stay honest: in development, roadmap, planned. No "coming very soon" as a substitute for a release.
6. **See a real demo.** A recording or a sequence of screenshots from the owner's laptop, of the same binary the stranger downloaded. A cinematic boot is not that demo.
7. **Pass an automated smoke check on the owner's laptop.** One script, exit 0 or not. The check runs on Windows + WSL, not on a cloud VM. An unrun gate stays open. `#417`–`#419` already show the failure: the pull request exists, the laptop gate did not run.
8. **Leave no secret, no public bind, and no non-commercial corpus on the product path.** Loopback stays the default. Weights stay out of git. Restrictive dialogue sets stay off the speaking path.

If any line fails, the product is unfinished. A green unit test on a cloud VM does not repair a failed line. Owner use does not repair a failed line.

Galion's own rules make the bar higher than a generic MVP. A wrong card is worse than a miss. A miss must be exactly "I don't know." Consent starts denied. Those rules stay. They do not excuse shipping nothing.

## 4. Thirty-day solo-founder rescue plan

No 16-hour days. The owner's brief records eight weeks of 16-hour days and founder burnout. That schedule produced the freeze now visible on GitHub: product default branches quiet since late November, 45 pull requests still open.

The next 30 days are a 6-hour day, five days a week. One product. One laptop. No new swarm.

### Rules for the 30 days

- One repository is writable: the product chosen in section 5.
- At most **one** open pull request on that repository.
- Cloud agents may draft a patch. They may not open a pile of sibling pull requests. They may not write a new strategy series.
- The owner merges, or the owner closes. Nobody else merges.
- Every day ends with a laptop smoke check or with a written "not run." A cloud compile is not the day's result.
- Sleep, food, and a stop time are part of the ship. A 16-hour day is how the last eight weeks failed.
- If the day produces a research file instead of a stranger-facing fix, the day failed.

### Week 1 — stop the bleeding

Days 1–2. Close stale pull requests listed above. Do not review them for merge. Closing is the review.

Day 3. Count, on the laptop, the knowledge cards that actually exist under `G:\galion` and under the GitHub tree. Write the two numbers. Run the truth gate on the laptop. Record hard failures, warnings, and the sourced share. Do not invent 4,200.

Day 4. Write the stranger README for the chosen product: download, one command, what good looks like, what the product will not do.

Day 5. Make the smoke script. It must fail on the current tree if the stranger path is missing. That failure is the baseline.

### Week 2 — make the artifact

Build only the missing stranger path: one archive, one start command, one offline open of the core loop. No new card-generation swarm. No new model. No new crate unless the start command cannot exist without it.

Credit every dependency in `CREDITS.md` of the repository being shipped. Do not edit `LICENSE`.

### Week 3 — stranger rehearsal

Give the archive to one person who is not the owner, or run the install on a clean WSL guest that does not already hold `G:\galion` paths. Time it. If it takes more than two minutes, the README or the archive is wrong. Fix that. Do not add features.

Record the laptop smoke result. If the smoke was not run, write **not measured**.

### Week 4 — cut the release or admit the miss

If the stranger test passed, cut a GitHub Release with assets, a checksum, and the laptop smoke log. If it failed, do not write a launch post. Write the miss. Keep the freeze on every other product.

### What AI is allowed to do in these 30 days

AI may draft the README, the smoke script, and a small packaging patch, one pull request at a time. AI may not open ranker research, OS packaging debates, investor decks, or a new persona. The owner listens to the product, or opens the card, on the laptop. That hour is the job.

## 5. Recommendations

The owner asked which **one** product to finish first. Three options were named. They are ranked below. Nothing in this section is a build order until Maciej reads it and approves.

### Rank 1 — Option B: Galion Knowledge

**Finish Galion Knowledge first.**

Reasons, in order:

1. **It can pass the stranger test without solving the unsolved machines.** A static pack and a small local reader do not need barge-in, a phrasebook, an OS image, or a 75-crate desktop. Voice and OS do.
2. **The honesty rule is already the product.** A card names a source, a date, and a speaker. A miss can stay empty. That is closer to a shippable Galion sentence than a companion that spoke a scripture card for "what's your name."
3. **The tree already holds a real pack.** GitHub `master` at `f1a91ae6` has 2,201 card JSON files. That is enough to ship a first pack. It is not 4,200, and it is not the 50,000–200,000 target. A first pack does not need the target.
4. **The failure mode is packaging, counting, and gating.** Those are 30-day jobs. Duplex voice on the 28 November evidence is not a 30-day stranger ship.
5. **Shipping Knowledge creates the first public proof that Galion can finish.** Zero releases with assets is the current public fact. One Knowledge release changes that fact.

What "finish" means for Knowledge, and nothing more:

- Laptop census of cards, sourced share, truth-gate hard failures.
- One downloadable archive of the static V2 site, or one small reader binary, with the cards inside or beside it.
- README: download, unpack, one command, open a card, see source/date/speaker.
- Laptop smoke: build or unpack, open one known card, query one missing title, confirm the unknown stays unknown.
- GitHub Release with assets.
- No new card swarm. No Next.js revival. No public host unless the owner separately decides to publish the static files.

Licences for the Knowledge ship path, from the knowledge README, `CREDITS.md`, and the upstream licence files:

| Piece | Code licence | Weights licence | Class |
| --- | --- | --- | --- |
| `galion-knowledge` repository | MIT | none in git | Permissive |
| Eleventy 3 | MIT ([eleventy LICENSE](https://raw.githubusercontent.com/11ty/eleventy/main/LICENSE)) | none | Permissive |
| Three.js 0.161, vendored | MIT ([three.js LICENSE](https://raw.githubusercontent.com/mrdoob/three.js/dev/LICENSE)) | none | Permissive |
| Lucide 0.378 | ISC, with MIT on Feather-derived icons ([Lucide licence](https://lucide.dev/license/)) | none | Permissive |
| `horbm-memory` / truth gate | MIT, Galion Labs | none | Permissive |
| Card-generation models named in knowledge `CREDITS.md` (Qwen2.5-1.5B-Instruct, SmolLM2-1.7B-Instruct, Phi-3.5-mini, Phi-4-mini, the DeBERTa checkers) | Apache-2.0 or MIT as recorded there | same as the card, Apache-2.0 or MIT | Permissive. Not required to **read** a shipped pack. |
| Qwen2.5-3B-Instruct | Qwen Research License | same, non-commercial | **Restrictive. Do not fetch. Do not ship.** |
| llama.cpp, if used to generate cards | MIT | none in that repository | Permissive |
| OpenStax passages on cards | n/a (content) | n/a | CC BY 4.0, attribution required. Permissive with attribution. |
| Wikipedia | n/a | n/a | Rejected as a source by the truth rules. |

A Knowledge release does not need a generative model on the reader's machine. If a model is used later to draft cards, the code licence and the weights licence both have to stay inside MIT, Apache-2.0, BSD, or MPL, and both have to be written down.

### Rank 2 — Option A: Galion One (Samantha Voice)

Voice is the soul of the company pages. The slogan is voice-only. The owner uses Galion One. That does not make it the first stranger ship.

Reasons it is second:

1. The last laptop conversation failed. Ordinary lines missed. One line spoke the wrong card. Barge-in did not fire. Silence-to-speaker was **not measured**.
2. The repair path is nine laptop steps, an owner-written phrasebook, and honest clocks. `#418` attempts part of that path and was not laptop-gated.
3. A stranger install currently means Rust, model fetches, loopback ports, and a README that says nothing is deployed.
4. Samantha and Jarvis remain internal test voices with rights holds. The product name on a call is Galion. A clone demo is not the ship.
5. Restrictive dialogue sets stay off the product. That is already decided. It also means the companion cannot borrow fluency from those packs.

What happens to Voice if Knowledge is first: freeze feature work for 30–90 days. Keep `#417`–`#419` as the only surviving voice branches. After Knowledge has a release, the owner may reopen Voice **only** as the nine-step laptop path, one pull request at a time, with the live 7881 process left alone.

Voice-path licences already recorded in `INVESTOR-QA.md` and the 28 November review, restated here so the freeze does not lose them:

| Piece | Code licence | Weights licence | Class |
| --- | --- | --- | --- |
| `galion-one-voice` | MIT (Perpetual Open MIT). GitHub SPDX shows `NOASSERTION` because of the extra Galion header; the LICENSE file is MIT. | none in git | Permissive |
| Vosk, including the lgraph model named for a laptop trial | Apache-2.0 | Apache-2.0 | Permissive |
| Piper trainer / sherpa-onnx path | MIT / Apache-2.0 | LJ Speech voice: public domain | Permissive if GPL espeak-ng data stays deleted |
| espeak-ng data beside Piper | GPL-3.0-or-later | n/a | **Restrictive** |
| Silero VAD | MIT | Treat ONNX as MIT only with the maintainer statement already required in credits; a badge has said CC BY-NC 4.0 | Permissive only with that statement |
| SpeexDSP | BSD-3-Clause | none | Permissive |
| DailyDialog, EmpatheticDialogues, OpenSubtitles-en mix | dataset terms | n/a | **Restrictive**, non-commercial. Off the product. |
| Blended Skill Talk, PersonaChat/ConvAI2 | CC BY 4.0 | n/a | Permissive with attribution, still research-only by owner rule |

### Rank 3 — Option C: Obsidian Open Mind / Galion OS

This is the long direction. It is the wrong first ship.

Reasons it is third:

1. There is no OS image. The README says so.
2. Open Mind's own README says no release was cut and no stack row is live.
3. The desktop does not start Galion One, Hermes, or memory. Shipping the shell first ships an empty room.
4. 17 open pull requests and 75 workspace packages are a maintenance surface, not a two-minute install.
5. Pi 5 work has commands and no board pass.

What happens to OS and Open Mind: freeze 90 days. No new boot film. No new crate. No Pi 5 claim. After a Knowledge release, and after Voice has a laptop conversation that passes the written gates, the OS can become a container for programs that already work.

Open Mind and OS licences: both trees carry MIT LICENSE files. Open Mind uses REUSE/`LICENSES/` rather than a root `CREDITS.md`. A later ship still has to credit every crate. That audit is not this 30-day job.

### What happens to Galion Research

Research is not one of the three named options. It stays frozen with the others. The desk is the owner's second "in use" app, and it still has no release, no deploy, an unbounded upload path, and zero `horbm` matches in the stack-map reading. It does not jump the queue.

### Clear alternatives, so the owner can refuse Rank 1

**Alternative A — Voice first.** Choose this only if the owner's non-negotiable goal for the next 30 days is a laptop conversation, not a stranger download. Then the 30 days are the nine-step path, `#418` laptop-gated, phrasebook written by the owner, and no Knowledge packaging. The stranger test will still fail at day 30 unless a binary with assets exists. This alternative spends the month on the hardest loop.

**Alternative C — OS first.** Choose this only if the owner accepts that day 30 still has no image a stranger can boot. This report does not recommend it.

**Alternative "package Voice as-is."** Rejected. Shipping the 28 November conversation as a download would publish the wrong-card bug.

**Alternative "keep swarming all three."** Rejected. That is the last eight weeks.

### Approval line

Maciej Grajczyk decides. Until that yes, no packaging work starts.

Recommended yes: **Option B, Galion Knowledge, 30 days, one release, everything else frozen, stale pull requests closed.**

## What this report refuses to claim

- A user count. Not published. Not measured.
- Revenue. Not published.
- A laptop smoke result for any product on 22 December 2026. **Not measured** on this VM.
- A remeasure of `G:\galion` disk use. **Not measured** here.
- That 4,200 sourced cards exist. **Not verified.** GitHub file count is 2,201 card JSON files.
- That 55 repositories are public. GitHub visibility on 22 December 2026: 15 public, 40 private.
- That closing pull requests or cutting a Knowledge release has happened. This file recommends. It does not merge, archive, or ship.

## Sources

Company and repository sources, read 22 December 2026 unless a page carries its own date:

- [galion-operating-system README](https://github.com/galion-studio/galion-operating-system)
- `docs/company/WHAT-IS-GALION.md`, `THE-WORLD.md`, `DEVELOPMENT-PLAN.md`, `INVESTOR-QA.md`, `POLITICIAN-QA.md` (company pages dated 28 November 2026)
- `docs/deep-dive/horbm.md`, `docs/STACK-MAP.md`, `docs/brand/archive/INDEX.md`, `tools/galion-status/README.md`
- [galion-one-voice README](https://github.com/galion-studio/galion-one-voice), [release v2.0.0](https://github.com/galion-studio/galion-one-voice/releases/tag/v2.0.0), open pull requests `#417`, `#418`, `#419`
- [galion-knowledge README](https://github.com/galion-studio/galion-knowledge), `CREDITS.md`, `v2/docs/TRUTH_GATE.md`, `v2/docs/truth-gate-report.md`, `v2/docs/CORE_PACK.md`, `v2/docs/MEMORY_STACK.md`
- [obsidian-open-mind README](https://github.com/galion-studio/obsidian-open-mind)
- [hermes-research README](https://github.com/galion-studio/hermes-research)
- [galion-studio organisation profile](https://github.com/galion-studio/galion-studio)
- GitHub organisation search `org:galion-studio` and open pull-request search, 22 December 2026

Outside sources:

- [DORA, State of AI-assisted Software Development 2025 (PDF)](https://services.google.com/fh/files/misc/2025_state_of_ai_assisted_software_development.pdf)
- [DORA 2025 report page](https://dora.dev/research/2025/dora-report/)
- [DORA, Balancing AI tensions, 10 March 2026](https://dora.dev/insights/balancing-ai-tensions/)
- [METR, early-2025 AI and experienced open-source developers, arXiv:2507.09089](https://arxiv.org/abs/2507.09089)
- [METR, uplift experiment update, 24 February 2026](https://metr.org/blog/2026-02-24-uplift-update/)
- [Greg Ross-Munro, The Million-Line MVP, 22 May 2026](https://gregrossmunro.com/the-million-line-mvp/)
- [Daniel Grant, Always Building, Never Shipping, 5 March 2026](https://danielgrant.co/posts/always-building-never-shipping)
- [Paul Graham, Do Things that Don't Scale](https://paulgraham.com/ds.html)
- [Y Combinator, The Art of Shipping Early and Often](https://www.ycombinator.com/blog/tips-ship-early-and-often/)
- [Eleventy LICENSE](https://raw.githubusercontent.com/11ty/eleventy/main/LICENSE)
- [three.js LICENSE](https://raw.githubusercontent.com/mrdoob/three.js/dev/LICENSE)
- [Lucide licence](https://lucide.dev/license/)

— Agent 2, hard-truth set, 22 December 2026
