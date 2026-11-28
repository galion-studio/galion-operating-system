This is a read of `cursor/opt-galion-server` at `dc5fcfe6`. Nothing was built, run, or committed. Laptop times below are the ones you already measured on binary `f4a3cb25`. Anything this branch has not been timed on the i7 is **not measured**.

## A. Verdict

It is a card reader with a microphone. The first ten seconds feel like a pause, then either "I don't know." or someone else's line.

The 80 ms tick is a sample grid. It is not the silence you hear, and the pass bar is aimed at the grid.

`gap_ms` is the distance between two frame starts. `first_audio_ms` is how long the sherpa worker took to fill a buffer. Neither one is silence-to-speaker.

A flat sentence cannot reach gap p50 under 300 ms. The backstop is 640 ms, and the server refuses any setting under 480 ms.

The single biggest reason it feels bad: you finish speaking, and the machine waits most of a second before it says the wrong thing.

## B. Top 10 flaws, by what you feel

1. **The pause you hear is the 640 ms backstop.** A flat contour, or too few good pitch frames, holds until `hold_ms`. The live server sets that to 640. `GALION_EOT_SILENCE_MS` is snapped to the 80 ms grid and clamped to 480–720, so the knob cannot reach 300. Your "how are you" gap of 720 ms matches the old hold (720) on `f4a3cb25`. This branch's 640 landed later (`30bc41e5`, 17:23 UTC), after that test. `horbm-poc/s3-duplex/src/duplex.rs:22`, `eot.rs:162-164`, `voice-stack/local-server/src/optional.rs:79-87`. Fix: keep 640 only for fillers and unfinished words. A finished line yields on the first quiet frame.

2. **The numbers on the page are the wrong clocks.** `gap_ms` subtracts frame starts. Both ends add 80 ms, so they cancel, and the result is the pause the ear counted. `first_audio_ms` starts when the text is queued and stops when the worker stores audible floats. The page prints that as "ttfa". Your 141 ms and 103 ms are that worker timer. The words still have to cross the socket and the sound device. `duplex.rs:218-225`, `duplex.rs:428-441`, `neural.rs:86-98`, `neural.rs:252-261`, `ui/duplex.html:150-151`. Fix: one wall-clock stamp, last loud mic sample to the first speech sample the browser actually schedules.

3. **The pass bar never looks at a flat sentence.** The ten scored turns are synthetic falls and rises. Their expected gaps are 80 ms and 160 ms, written into the test. The flat turn is asserted at 720 ms and left out of the percentile. A nod counts as first audio. A PASS here can sit next to a 640 ms live pause. `measure.rs:194-212`, `measure.rs:246-263`, `measure.rs:313-322`, `s3-duplex/NOTES.md:156-163`. Fix: score flat live speech, and count only speech samples, never a nod or a hum.

4. **The reply you will actually say throws away the early synthesis.** A pack hit is stored as source `"pack"`. The prerender match demands a non-empty card id. The id comes from a `card:` prefix, so a pack line and "I don't know." both get an empty id, cancel the worker, and start sherpa at the end of the turn. `brain.rs:306-314`, `duplex_mode.rs:619-624`, `duplex.rs:826-842`. Fix: prerender the line `turn_heard` will speak, and play it when the partial is stable.

5. **A "successful" prerender plays a hum.** While sherpa is busy, the mouth substitutes an mm-hm and that chunk is what gets stored. On a match, any non-zero stored sample is played, so the hum wins over the speech buffer. `live.rs:49-71`, `live.rs:94-96`, `duplex.rs:829-833`. Fix: store and play speech samples only. Silence means "not ready".

6. **The ear that would end the turn early is hearing the wrong words.** Early yield already exists: one quiet frame when the prefix says P(end) at least 0.5 and the completion is the line you said. It was in `f4a3cb25`. Vosk then heard "how are you" as "where you", so the prefix looked up the wrong string and the turn fell through to the long hold. `finish_utterance` returns the last partial and resets. It does not flush the lattice. `duplex.rs:656-674`, `duplex_mode.rs:662`, `vosk.rs:64-72`. Fix: a better partial first. The pause logic is already there.

7. **You cannot break in on the dot, and the live run never armed.** Barge arms on energy after echo is ruled out. RMS must reach 200. The code comment says browser echo cancellation held the live mic under that. `/duplex` and the Galion One page now request cancellation off (`30bc41e5`, after your test). `/dot` still asks for it, and it never handles `barge_in`. `prosody.rs:11-15`, `duplex.rs:595-607`, `ui/dot/app.js:63-70`, `ui/dot/app.js:203-204`. Fix: same mic constraints and the same stop on every page.

8. **A confident wrong card still speaks, and the pack speaks a stranger.** On `f4a3cb25`, "what's your name" was the Quran card. This branch refuses a cover hit with no strong content word (`6791a4d8`, 17:25 UTC, after your test). "name" and "your" are not strong words. A short card, or an alias, still passes. The pack then speaks the most common next line from other people's dialogues, with no persona check beyond a profanity list. "My name is James" is your laptop report. That sentence is not in git. `cards.rs:319-329`, `cards.rs:1055-1078`, `brain.rs:251-265`, `replies.rs:25-36`, `replies.rs:328-346`. Fix: social lines from a short list written for Galion. Use the pack only as P(end).

9. **The first frame of neural speech is one whole ONNX call.** sherpa's progress callback fires once, at the end of the piece. Later 80 ms frames are copies out of that buffer. The pooled p95 gate can pass while that one call is the slow frame. `m1-mouth/NOTES.md:29-30`, `m1-mouth/NOTES.md:63-65`, `m1-mouth/src/mouth.rs:530-532`. Laptop duration of that call: **not measured** in this review. The poc binary still defaults to Matcha (`s3-duplex/src/main.rs:115`). The server defaults to Piper (`local-server/src/main.rs:34-35`). Fix: start that one call while the person is still talking, so the wait sits inside their sentence.

10. **Vosk runs on the tick, and a slow tick does not show up in `gap_ms`.** Each mic frame blocks the socket task until the duplex thread has finished `accept_waveform`, the brain, and the resample. The sample clock still advances 80 ms. If the accept takes longer than 80 ms, the browser gets ahead and the speaker falls behind. That overrun is **not measured**. `server.rs:853-856`, `duplex_mode.rs:481-492`, `vosk.rs:81-86`. Fix: time the accept on the laptop. Move it off the tick only if that number is over 80 ms.

## Timing truth

The wire frame is real. 16 kHz times 80 ms is 1 280 samples (`s3-duplex/src/lib.rs:42-47`). The browser holds the mic until that buffer is full, then sends it (`ui/duplex.html:66`, `ui/duplex.html:239`). The server consumes one such buffer per tick (`duplex_mode.rs:481-492`). There is no sleep that forces the ear thread to wake every 80 ms. The only wall-clock 80 ms interval is the mood JSON timer (`server.rs:664-668`). Speaker slices after the first are held 80 ms apart only when one reply contains more than one slice (`server.rs:940-949`). A live duplex tick usually has one slice, so it goes out as soon as the tick returns.

What you wait through, after you stop:

- The rest of the current capture frame, up to 80 ms, before the server even sees the end.
- Quiet frames until yield. One frame (80 ms) on a strong fall, a question rise, or a prefix end. Two frames (160 ms) on a mild fall. Eight frames (640 ms) when the contour is flat or the pitch tracker never got three good frames (`eot.rs:144-164`, `eot.rs:21-23`). Speaking rate is a constant 3 Hz, so a pace drop is never detected (`prosody.rs:16-18`). That makes a mild fall easier to accept. It does not create the fall. Real-mic pitch on this estimator is **not measured**.
- Then the mouth. If the worker is still in ONNX, the frame you hear is an mm-hm, and the words come on a later frame (`live.rs:46-48`).
- Then the browser. `/duplex` schedules the buffer 20 ms after `currentTime` (`duplex.html:194`). The Galion One page schedules at `currentTime` (`index.html:1116`). The sound device's own delay is **not measured**.

The heard gap is that sum. `gap_ms` is only the second bullet. `first_audio_ms` is only the worker's share of the third.

The fastest honest path that can beat first speech under 200 ms and a heard gap under 300 ms:

The prefix end must fire on the first quiet frame, the speech samples must already be in the buffer, and the code must play those samples. 80 ms of confirm-silence plus a capture tail under 80 ms plus a browser schedule of 20 ms can land under 200 ms only when synthesis is already finished. A 640 ms backstop misses 300 ms by arithmetic, before the sound device is added. Hiding the ONNX call inside the person's own sentence is the only CPU move that does not require a faster model.

## C. Delete and keep

Questioned, then kept, changed, or deleted. Owner rules stay.

| Piece | Who it is for | Call | Why |
| --- | --- | --- | --- |
| 80 ms frame on the wire | The lock and the duplex contract | KEEP | It is the packet size. It is not a promise about the pause. |
| "I don't know." on a miss | Owner rule | KEEP | Honesty. The cost is that small talk dies there. |
| CPU, local, no cloud model on the live path | Owner rule | KEEP | The quality ceiling is retrieval plus a small TTS. |
| Prefix FST as P(end) | The early-yield path | KEEP | It is the only way under 300 ms. |
| Pack lines as the spoken reply | The hope of small talk | DELETE from the mouth | They are other people's lines. Research-only data. |
| 640 ms as the common pause | A fear of cutting someone off | CHANGE | It makes the gap target impossible. Keep it for "and", "the", "um". |
| Card prerender | Early audio | CHANGE | Point it at the line that will be spoken. |
| Wait-hum and live nods | A duplex feeling | DELETE from the live tick | They are counted as first audio, and the hum is what a matched prerender plays. |
| FARGAN on speech | A smoother | DELETE the plan | `m2-expressive/src/lib.rs:8-18` says it cannot take Piper or CHIMERA audio. The bench uses a stand-in feature frame. |
| Emotion on the duplex tick | A mood | DELETE from the tick | No weights. Brand rule: do not claim a mood. `listener_point` still runs every frame (`duplex_mode.rs:485-488`, `duplex_mode.rs:734-746`). |
| CHIMERA as a live mouth | A physical voice | DELETE from the server | The server already rejects it (`main.rs:143-144`). The poc binary still defaults to Matcha. |
| Matcha as the server mouth | A faster first call | DELETE as the default | The server already defaults to Piper. A kettle WER of 0.6667 is **unverified** in this tree. |
| Cards as the fact brain | Knowledge | KEEP | With `confident()`. Social turns need a separate short list. |
| Half-duplex POST path | The old page | KEEP until duplex is proven on the laptop | `begin_take` now resets the shared ear (`duplex_mode.rs:815-823`). That commit is after `f4a3cb25`. Untested here. |
| Vosk small | The ear | KEEP this week | Same API. Judge the lgraph model on the laptop before a new ear. |

Delete from the live process, in this order: `hold_if_waiting` (`live.rs`), `maybe_nod` (`duplex.rs`), `listener_point` on the duplex thread (`duplex_mode.rs`), and `PrefixReplies::strong` / `weak` as the spoken line (`brain.rs`). Leave the research crates on disk until those call sites are gone. If a month later nothing calls FARGAN, `m2-expressive/src/fargan.rs` can go too.

## D. Solutions

**Heard gap under 300 ms.**

- Use the prefix end you already have, and stop clamping the backstop at 480 ms. No new dependency. Chosen below.
- A streaming Zipformer ear so the partial is right often enough for that end to fire. sherpa-onnx code is Apache-2.0 (permissive). ONNX Runtime is MIT (permissive). `sherpa-onnx-streaming-zipformer-en-20M-2023-02-17` is tagged Apache-2.0 on its card (permissive). https://github.com/k2-fsa/sherpa-onnx
- Vosk `vosk-model-en-us-0.22-lgraph`, already fetched by `horbm-poc/scripts/fetch-vosk-lgraph.sh`. Code and weights Apache-2.0 (permissive). Same `accept_waveform` call. Speed on this laptop is **not measured**.

**First speech under 200 ms.**

- Prerender the real reply during the sentence, and play speech samples. Piper and the lexicon you already ship. Piper trainer MIT (permissive). `en_US-ljspeech-medium` is LJ Speech, public domain (permissive). sherpa-onnx Apache-2.0, ONNX Runtime MIT. `m1-mouth/CREDITS.md`.
- Kokoro-82M weights are Apache-2.0 (permissive). https://huggingface.co/hexgrad/Kokoro-82M The sherpa Kokoro path wants espeak-ng, which is GPL-3.0 (restrictive). This repo already deletes that data. Skip it.
- A split streaming Kokoro exists (`marcosremar2/kokoro-82m-streaming-onnx`, card Apache-2.0). It is a second model and a fine-tune. It does not beat prerender until the laptop shows the Piper call itself is the miss.

**Barge.**

- The energy arm you have, with echo cancellation off and a `barge_in` handler on `/dot`. No new model.
- Zero-lag correlation will miss a delayed speaker bleed and can treat it as the user (`duplex.rs:901-944`). A delayed echo search is the later fix, after the laptop shows false barges.

**Social answers.**

- About twenty lines written for Galion: hello, name, how are you, thanks. No dataset. No license issue.
- The 8M pack stays P(end) only. DailyDialog and the others stay research-only (restrictive). Do not speak them.

## E. Path, after you say yes

Nothing below is built until you approve.

1. **Add one honest timer, then stop.** Stamp wall time at the last mic sample with RMS at least 200, and again at the first browser buffer that is speech rather than a nod or a hum. Print both next to today's `gap_ms` and `first_audio_ms`. Why: every later change is judged on a lying clock until this exists. Other option: trust the page. Rejected, because the page is the worker timer and the frame-start gap.

2. **Stop playing the hum and the nod on the live tick.** Why: they occupy the first audible moment and they make a prerender "hit" play the wrong audio. Other option: keep nods and cap their peak. Rejected until the words arrive on time. The schedule is already capped at 4 800 ms (`backchannel.rs:12`). The live gesture has no peak cap.

3. **Prerender the line that will be spoken, and do not cancel it when the id is empty.** Start when the partial has two words and P(end) is at least 0.5. Why: that hides the one ONNX call inside the person's sentence, which is the only way under 200 ms on this CPU. Other options: Kokoro, or a shorter Piper clause only. The clause cut is already 3 to 5 words (`m1-mouth/src/mouth.rs:247-266`). A new voice waits on the laptop number from step 1.

4. **Leave the 640 ms hold for fillers and unfinished words. Let a finished line end on the first quiet frame.** Raise the floor in `optional.rs` so an experiment can set 160 or 240. Why: 480 ms still misses the target, and early yield is already written. Other option: cut the hold to 240 for everything. Rejected, because "and" and "um" would clip people.

5. **Speak a short Galion list for hello, name, how are you, and thanks. Stop speaking pack lines.** Keep the prefix for P(end). Why: the first ten seconds are these lines, and the pack's answer is a stranger. Other option: keep the pack and filter names. Rejected. The data is research-only, and the voice would still be someone else's.

6. **Make `/dot` match the other pages: echo cancellation off, and stop playback on `barge_in`.** Why: that is the page that still cannot be interrupted. Other option: a new barge model. Rejected. The live failure was the mic being ducked under RMS 200.

7. **On the laptop, time Vosk small against the lgraph model you can already fetch.** Same server, port 7882. If the partial becomes "how are you" and the accept stays under 80 ms, stop. If the accept is over 80 ms, then try the sherpa streaming Zipformer 20M. Why: the wrong partial is what sent you to the 720 ms hold. A new ear is the second try, not the first.

## F. Budget

Spend nothing.

The miss is the pause, the clock, and the line that gets spoken. Those are code. Piper, Vosk, the prefix, and the lgraph model are already local. A RunPod hour or an OpenRouter call would train or query a model the live path is not allowed to use, and it would not move the 640 ms hold. Revisit money only if step 1 shows the Piper call, after a good prerender, is still the piece above 200 ms. That number does not exist yet.

## G. Laptop test

WSL Ubuntu, repo `/mnt/g/galion/work`. This does not bind 7881. `run-turn-test.sh` exits 1 if you pass 7881. Nothing listens until you start it. Ctrl-C stops it.

```sh
export RUSTUP_HOME=/opt/galion/rustup
export PATH="$RUSTUP_HOME/toolchains/1.100.1-x86_64-unknown-linux-gnu/bin:$PATH"
cd /mnt/g/galion/work
export HORBM_DATA=/mnt/g/galion/work/horbm-poc/data
export GALION_HORBM_KNOWLEDGE=/mnt/g/galion/horbm/knowledge
export GALION_VOSK_MODEL=/path/to/vosk-model-small-en-us-0.15
export GALION_PREFIX_INDEX=/mnt/g/galion/work/horbm-prefix/index/prefix.fst
export GALION_CONVO_REPLIES=/mnt/g/galion/work/horbm-prefix/index
sh horbm-poc/m1-mouth/scripts/fetch-voice.sh
sh horbm-poc/scripts/run-turn-test.sh 7882
```

Exit 0 means you stopped it with Ctrl-C. Exit 1 means the toolchain, an env var, or the build failed.

In a second shell, after `GET http://127.0.0.1:7882/health` shows `"duplex": true`:

```sh
python3 horbm-poc/scripts/smoke-duplex.py /path/to/hello.wav --port 7882
python3 horbm-poc/scripts/smoke-duplex.py /path/to/how-are-you.wav --port 7882
python3 horbm-poc/scripts/smoke-duplex.py /path/to/whats-your-name.wav --port 7882
python3 horbm-poc/scripts/smoke-duplex.py /path/to/kettle.wav --port 7882 --barge /path/to/barge.wav
```

Exit 0 means the socket took the wav and printed `first_audio_ms`, `gap_ms`, and `barge_ms`. A missing field prints `not measured`. Exit 1 means no connection. Exit 2 means the wav could not be read. Exit 3 means `--barge` was set and no `barge_in` arrived.

What those prints prove, and what they do not:

- `gap_ms` under 300 proves the frame-start pause was short. It does not prove the speaker was early.
- `first_audio_ms` under 200 proves the worker filled its buffer that fast. It does not prove you heard words by then.
- `barge_ms` at most 160, with exit 0, proves the server armed and stopped. Exit 3 proves it did not.

The number that proves a real fix is a wall-clock stamp you add in step 1: last loud sample to the first scheduled speech buffer, p50 under 300 ms, and that same delay under 200 ms for the first words. Until that stamp exists, a green smoke line is the old clock.

Open `http://127.0.0.1:7882/duplex` and `http://127.0.0.1:7882/` and say the same four lines. The log's "ttfa" and "gap" are the two fields above. Then open `http://127.0.0.1:7882/dot` and talk over the reply. A stop there is the `/dot` fix. No stop is the current page.

Optional ear check, still on 7882, after `sh horbm-poc/scripts/fetch-vosk-lgraph.sh`:

```sh
export GALION_VOSK_MODEL=/path/printed/by/fetch-vosk-lgraph.sh
sh horbm-poc/scripts/run-turn-test.sh 7882
```

The proof is the partial text for "how are you", plus whether the duplex thread stays inside 80 ms per frame. Both are **not measured** until you run it. If the accept is slower than the frame, the sample-clock gap will look fine while the speaker slips.

Galion Studio. Maciej Grajczyk. 28 Nov 2026.
