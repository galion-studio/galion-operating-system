# Founder vision audio archive

Offline local archive for founder voice memos. One page. Search the spoken words. Play the local recording when the file sits on this machine.

This folder is HTML, CSS, vanilla JavaScript, and one POSIX helper. No framework. No CDN.

## Open the page

Serve this folder on loopback:

```
python3 -m http.server 8765 --bind 127.0.0.1
```

Then open `http://127.0.0.1:8765/`.

The page loads `manifest.json` when that local file exists. If it does not, the page falls back to `manifest.example.json` and labels the view as example / reference data.

## What you see

- Obsidian ground and a quiet amber-to-violet wash.
- One recording at a time: title, speaker, date, native audio controls.
- Search across timestamped transcript spans. A match highlights. A click seeks the audio when the local file is present.
- Technical facts stay behind **Show more**.

## Local audio

Private `.m4a` and `.wav` recordings stay on the laptop, typically under `G:\galion`. They are not committed.

To play the 26 December 2026 vision memo, copy the local file to:

```
audio/2026-12-26-galion-one-interface-vision.m4a
```

or the same stem with `.wav`. The example manifest points at those relative paths.

## Transcribe a new memo

On GALION-STUDIO, CPU only:

```
pip install faster-whisper
./transcribe-local.sh
./transcribe-local.sh /mnt/g/galion/vision-reference/memo.m4a
```

The helper:

- runs `faster-whisper` with `device="cpu"` and `compute_type="int8"`
- hides CUDA and HIP devices from the process
- appends a real transcript entry to local `manifest.json`
- writes Markdown under `exports/`, ready to link from `docs/GALION-FOREVER-REFERENCE.md`

It does not invent text. If a file yields no speech, that file is left out of the manifest.

Default model size is `small`. Override with `WHISPER_MODEL`.

`manifest.json`, `audio/`, and `exports/` are local working files. The first run copies `manifest.example.json` into `manifest.json`, then appends. An id already in the manifest is skipped.

## Example transcript

`manifest.example.json` carries Maciej Grajczyk's 26 December 2026 verbatim vision transcript. The supplied note records the source audio as 106.1 seconds, recorded 2026-12-26 19:34 CET. The supplied transcript is one span. Finer timestamps were not in that note. Measured segment times come from `transcribe-local.sh` on the local audio.

## Credits

- [faster-whisper](https://github.com/SYSTRAN/faster-whisper) — MIT, SYSTRAN. CPU int8 transcription.
- [CTranslate2](https://github.com/OpenNMT/CTranslate2) — MIT, SYSTRAN and the OpenNMT authors. Inference engine used by faster-whisper.
- [OpenAI Whisper](https://github.com/openai/whisper) — MIT, OpenAI. Model family.
- [whisper.cpp](https://github.com/ggml-org/whisper.cpp) — MIT, the ggml authors. Same Whisper family; this helper uses faster-whisper, not whisper.cpp.

This surface does not vendor those projects.

## Licence

MIT. Copyright (c) 2026 Galion Labs.
