# Adaptive companion shell

One window. One prompt. One `--u` unit.

This folder is an offline preview of a Galion companion surface. It scales from a single viewport unit so the same HTML, CSS, and JavaScript can sit on a laptop, a phone, a Smart TV, or a watch. It does not call Hermes. Replies are labelled demo state.

Open `index.html` in a browser, or serve this folder on loopback:

```
python3 -m http.server 8765 --bind 127.0.0.1
```

Then open `http://127.0.0.1:8765/`.

## What you see

- Obsidian ground, amber-to-violet wash, one flat dot.
- One bar. Type, or Speak when the browser exposes speech recognition.
- One reply. Technical facts stay behind **Show more**.
- A demo label. Nothing here is live telemetry.

## The `--u` unit

`--u` is one percent of the short side of the viewport, then clamped so type stays readable:

| Form | How it is chosen | `--u` |
|---|---|---|
| glance | short side ≤ 430 and long side ≤ 520 | 1.35% of the short side, 3.2–5.2 px |
| hand | short side ≤ 540 | 1.15% of the short side, 4–6.6 px |
| room | short ≥ 720, long ≥ 1100, coarse pointer or no hover | 1.35% of the short side, 10–18 px |
| desk | everything else | 0.95% of the short side, 5–9.2 px |

Form comes from viewport metrics, plus pointer and hover media. There is no per-device stylesheet pack.

- **desk** — laptop and desktop. A calm centred measure.
- **hand** — phone. Full column, prompt in reach, safe-area padding.
- **room** — Smart TV at ten feet. Larger type, larger hits, overscan inset. No tiny controls.
- **glance** — watch. Square or circle. One focus: the ask, or the last reply. Tap the reply to ask again.

Until script runs, CSS falls back to `clamp(4px, 1vmin, 11px)`.

## Rules this preview keeps

- Pure HTML, CSS, and vanilla JavaScript. No framework. No CDN.
- Local-first. Works from the file, or from `127.0.0.1`.
- Sample replies are demo state. They are not a live model.
- Brand tokens follow `docs/brand/BRANDING-V2.md`. Type uses the brand fallback stack. This folder does not fetch a font.

## Licence

MIT. Copyright (c) 2026 Galion Labs.

Inspired by Galion OS viewport discipline and the one-window Hermes GUI described in the repository README: one window, one gradient, one prompt field. No third-party library is vendored here.
