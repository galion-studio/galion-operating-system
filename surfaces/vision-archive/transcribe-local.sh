#!/bin/sh
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 Galion Labs
#
# CPU-only local transcription for founder voice memos.
# Uses faster-whisper (MIT) with int8 on the CPU. Does not call a cloud model.
# Never writes .m4a or .wav into git. Writes local manifest.json and Markdown
# under this folder only.
#
# Usage, from this folder, on GALION-STUDIO:
#   ./transcribe-local.sh
#   ./transcribe-local.sh /mnt/g/galion/vision-reference/memo.m4a
#   WHISPER_MODEL=small ./transcribe-local.sh path/to/memo.wav

set -eu

ROOT=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
MANIFEST="$ROOT/manifest.json"
EXAMPLE="$ROOT/manifest.example.json"
EXPORT_DIR="$ROOT/exports"
AUDIO_DIR="$ROOT/audio"

# CPU first. Hide accelerators from this process.
CUDA_VISIBLE_DEVICES=""
HIP_VISIBLE_DEVICES=""
export CUDA_VISIBLE_DEVICES HIP_VISIBLE_DEVICES

WHISPER_MODEL="${WHISPER_MODEL:-small}"
PYTHON="${PYTHON:-python3}"

if ! command -v "$PYTHON" >/dev/null 2>&1; then
  echo "python3 is required." >&2
  exit 1
fi

if [ ! -f "$EXAMPLE" ]; then
  echo "manifest.example.json is missing." >&2
  exit 1
fi

mkdir -p "$EXPORT_DIR" "$AUDIO_DIR"

FILES=""
if [ "$#" -gt 0 ]; then
  for path in "$@"; do
    if [ ! -f "$path" ]; then
      echo "Not a file: $path" >&2
      exit 1
    fi
    case "$path" in
      *.m4a|*.M4A|*.wav|*.WAV) ;;
      *)
        echo "Only .m4a and .wav are accepted: $path" >&2
        exit 1
        ;;
    esac
    FILES="$FILES
$path"
  done
else
  for dir in "$AUDIO_DIR" \
    "${GALION_VISION_DIR:-}" \
    "/mnt/g/galion/vision-reference" \
    "/mnt/g/galion/work/vision-reference"
  do
    [ -n "$dir" ] && [ -d "$dir" ] || continue
    for path in "$dir"/*.m4a "$dir"/*.wav "$dir"/*.M4A "$dir"/*.WAV; do
      [ -f "$path" ] || continue
      FILES="$FILES
$path"
    done
  done
fi

FILES=$(printf '%s\n' "$FILES" | sed '/^$/d')
if [ -z "$FILES" ]; then
  echo "No .m4a or .wav found. Pass a file, or put memos in audio/ or /mnt/g/galion/vision-reference." >&2
  exit 1
fi

GALION_TRANSCRIBE_FILES="$FILES"
export GALION_TRANSCRIBE_FILES

"$PYTHON" - "$ROOT" "$MANIFEST" "$EXAMPLE" "$EXPORT_DIR" "$WHISPER_MODEL" <<'PY'
import json
import os
import sys
from datetime import datetime, timezone
from pathlib import Path

root = Path(sys.argv[1])
manifest_path = Path(sys.argv[2])
example_path = Path(sys.argv[3])
export_dir = Path(sys.argv[4])
model_size = sys.argv[5]
audio_paths = [Path(p) for p in os.environ.get("GALION_TRANSCRIBE_FILES", "").splitlines() if p.strip()]

try:
    from faster_whisper import WhisperModel
except ImportError:
    sys.stderr.write(
        "faster-whisper is required. On GALION-STUDIO: pip install faster-whisper\n"
    )
    sys.exit(1)

if manifest_path.is_file():
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
else:
    # Keep the 26 December 2026 reference entry. New memos append beside it.
    manifest = json.loads(example_path.read_text(encoding="utf-8"))
    manifest["note"] = (
        "Local manifest written by transcribe-local.sh. "
        "Audio files stay on this machine."
    )

manifest["example"] = False
manifest["label"] = "Local archive"
entries = manifest.setdefault("entries", [])
known = {entry.get("id") for entry in entries}

pending = [path for path in audio_paths if path.stem not in known]
for path in audio_paths:
    if path.stem in known:
        print("Skip %s: already in manifest.json." % path.stem)

if not pending:
    print("No new entries.")
    sys.exit(0)

print("Loading faster-whisper model %s on CPU, compute_type int8." % model_size)
model = WhisperModel(model_size, device="cpu", compute_type="int8")

def stamp():
    return datetime.now(timezone.utc).astimezone().isoformat(timespec="seconds")

def fmt_time(seconds):
    seconds = max(0.0, float(seconds))
    minutes = int(seconds // 60)
    rest = seconds - minutes * 60
    return "%d:%05.2f" % (minutes, rest)

def local_audio_ref(path):
    audio_dir = root / "audio"
    try:
        resolved = path.resolve()
        if resolved.parent == audio_dir.resolve():
            return "audio/" + resolved.name
    except OSError:
        pass
    suffix = path.suffix.lower()
    dest = audio_dir / (path.stem + suffix)
    if dest.is_file():
        return "audio/" + dest.name
    return str(path)

written = []
for path in pending:
    entry_id = path.stem

    print("Transcribing %s" % path)
    segments_iter, info = model.transcribe(str(path), beam_size=5, vad_filter=True)
    segments = []
    texts = []
    for segment in segments_iter:
        text = (segment.text or "").strip()
        if not text:
            continue
        segments.append(
            {
                "start": round(float(segment.start), 2),
                "end": round(float(segment.end), 2),
                "text": text,
            }
        )
        texts.append(text)

    if not texts:
        sys.stderr.write("No speech transcribed from %s. Manifest was not changed for this file.\n" % path)
        continue

    duration = None
    if getattr(info, "duration", None) is not None:
        duration = round(float(info.duration), 2)
    elif segments:
        duration = segments[-1]["end"]

    audio_ref = local_audio_ref(path)
    audio_list = [audio_ref]
    sibling_wav = "audio/" + path.stem + ".wav"
    sibling_m4a = "audio/" + path.stem + ".m4a"
    for extra in (sibling_m4a, sibling_wav):
        if extra not in audio_list and (root / extra).is_file():
            audio_list.append(extra)

    entry = {
        "id": entry_id,
        "title": entry_id.replace("-", " "),
        "speaker": "Maciej Grajczyk",
        "transcribed_at": stamp(),
        "recorded_at": None,
        "recorded_label": "recording time not stored on this file",
        "timezone": "local",
        "duration_s": duration,
        "audio": audio_list,
        "source_audio": str(path),
        "transcript_source": "faster-whisper %s, CPU, int8, local transcription." % model_size,
        "segment_note": "Segment times measured by faster-whisper on this machine.",
        "language": getattr(info, "language", None),
        "transcript": " ".join(texts),
        "segments": segments,
        "model": {
            "engine": "faster-whisper",
            "size": model_size,
            "device": "cpu",
            "compute_type": "int8",
        },
    }
    entries.append(entry)
    known.add(entry_id)
    written.append(entry)

if not written:
    print("No new entries.")
    sys.exit(0)

manifest_path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
print("Wrote %s" % manifest_path)

index_lines = [
    "# Founder vision archive export",
    "",
    "Local Markdown from transcribe-local.sh. Link these notes from `docs/GALION-FOREVER-REFERENCE.md`.",
    "Audio stays on this machine.",
    "",
]
def write_entry_markdown(entry):
    md_path = export_dir / (entry.get("id") + ".md")
    if md_path.is_file() and entry.get("id") not in {item.get("id") for item in written}:
        return md_path
    duration = entry.get("duration_s")
    audio_ref = (entry.get("audio") or ["local audio"])[0]
    lines = [
        "# " + (entry.get("title") or entry.get("id")),
        "",
        "- Speaker: " + (entry.get("speaker") or "not recorded"),
        "- Recorded: " + (entry.get("recorded_label") or entry.get("recorded_at") or "not recorded"),
        "- Duration: " + (str(duration) + " s" if duration is not None else "not measured"),
        "- Audio: local only, not in git (`" + str(audio_ref) + "`)",
        "- Transcript: " + (entry.get("transcript_source") or "stored with the manifest entry"),
        "",
        "Ready to link from `docs/GALION-FOREVER-REFERENCE.md`.",
        "",
        "## Transcript",
        "",
    ]
    segments = entry.get("segments") or []
    if segments:
        for segment in segments:
            lines.append(
                "- [%s – %s] %s"
                % (fmt_time(segment.get("start") or 0), fmt_time(segment.get("end") or 0), segment.get("text") or "")
            )
    elif entry.get("transcript"):
        lines.append(entry["transcript"])
    lines.append("")
    md_path.write_text("\n".join(lines), encoding="utf-8")
    return md_path

for entry in entries:
    md_path = write_entry_markdown(entry)
    index_lines.append("- [%s](%s)" % (entry.get("title") or entry.get("id"), md_path.name))
index_lines.append("")
(export_dir / "INDEX.md").write_text("\n".join(index_lines), encoding="utf-8")
print("Wrote %s" % (export_dir / "INDEX.md"))
PY
