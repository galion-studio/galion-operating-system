# Important rules

IMPORTANT RULES (Maciej Grajczyk, owner):
1. First principles: if it is not needed it should not exist. Lightweight but powerful. First make it work, then make it beautiful. Do not overwork it.
2. Don't reinvent the wheel. Search GitHub and Linux first and use good, lightweight MIT, Apache-2.0, BSD or MPL code with credits in CREDITS.md. Build only what doesn't exist. For every dependency and model, report the code license AND the weights license, and say whether each is permissive or restrictive. Never edit any license file.
3. Rust, CPU only, local-first. No GPU, no paid APIs, no cloud model calls. Real numbers only. Never invent measurements. Say "not measured" when a number wasn't measured.
4. Do NOT open a pull request. Commit and push only to your own new branch. No force-push. Do not touch other branches, open PRs, the root workspace Cargo.toml, config.yaml, LOCKS.toml or persona files.
5. Never commit WAVs, model weights, dictionaries, datasets, built indexes or HORBM English cards. Add fetch scripts that download them under horbm-poc/data/ (gitignored) instead.
6. GitHub is only for merging. We do NOT test on GitHub CI. Your VM numbers are hints only. The real gate is the owner's laptop: Windows plus WSL Ubuntu, i7-13620H, repo at /mnt/g/galion/work/. End your report with exact copy-paste WSL commands (fetch, test, bench) and the exit-code meaning. Nothing binds a port except to 127.0.0.1, and nothing listens by default.
7. Pass bar for HORBM, which must feel like a duplex model: RTF < 1 (target < 0.3), p95 < 80 ms per 80 ms chunk, first audio < 200 ms, response gap p50 < 300 ms, barge-in stop <= 160 ms. A miss answers exactly "I don't know.".
8. The cloud VM is ONLY for writing code. Do not run tests, benchmarks or servers there and do not report VM numbers. `cargo check` and `cargo build` to make sure it compiles are fine. All testing happens on the owner's laptop.
9. Never touch or restart the live 7881 service. Build a test server that binds 127.0.0.1:7882 by default (port flag).

10. NEVER add, change or write into the HORBM knowledge cards (GALION_HORBM_KNOWLEDGE). Leave the knowledge alone.
11. The conversational datasets (DailyDialog, EmpatheticDialogues, Blended Skill Talk, PersonaChat/ConvAI2, OpenSubtitles-en) are research-only / non-commercial. Never commit them or anything built from them. Build steps run on the laptop and write to gitignored paths only.

Repo: galion-studio/galion-one-voice. Base: branch cursor/horbm-7882-duplex-wire @ 29259e8ce21ae6f5465306d0c7ab3bbcafe02fa4 (duplex in samantha-local, horbm-prefix crate in voice-stack/horbm-prefix, duplex_mode.rs). rustc 1.100.1.

LIVE LAPTOP TEST FACTS (28 Nov 17:54-18:06 CET, live 7881, binary f4a3cb25):
- POST /v2/say text: hello -> "Hi there! How can I help?" (smalltalk-hello card); "how are you" -> "I don't know."; "what's your name" -> WRONG card world.religion.quran-9-5; thanks -> ok; "what is a kettle" -> "I don't know.".
- WS /v1/samantha: hello first_audio 141 ms; "how are you" Vosk heard "where you" -> miss, gap 720 ms; "what's your name" first_audio 103 ms, wrong Quran line (draft also picked it); a 3-sentence clip split into 3 EOTs, all "I don't know."; a 10 s ramble split into 4, all misses; "hmm" made no turn (ok); barge-in DID NOT fire on live.
- POST /v1/turn (the Galion One page path): a sticky shared Vosk ear kept appending each new take to the owner's earlier ramble, so EVERY HTTP take missed. The owner's live mic test on the Galion One page: 10 s of speech became ONE utterance -> miss -> "I don't know.".
- The English conversational pack prefix.fst (fst Map, keys normalize(prefix)+0x1F -> (total<<32)|end_count, and +next_word -> count) gives ONLY P(end of turn) and completions of the USER's words. It stores NO replies. Prompt/response pairs exist only in the raw source dialogues on the laptop: /mnt/g/galion/research-data/dialogue/{daily-dialog,empathetic-dialogues,blended-skill-talk,personachat-convai2,opensubtitles-en}, and in /mnt/g/galion/work/horbm-prefix/index/holdout.jsonl with lines {"dataset","id","turns":[user,other,user,other,...]}. extract_english() in voice-stack/horbm-prefix/src/extract.rs already reads those sources. normalize(): lowercase, punctuation -> spaces.
12. Galion is open by default. Everything we build stays MIT, free and open for everyone, and we give it back. Use only open-licensed code (MIT/Apache/BSD/MPL) and credit every project in CREDITS.md.
