# Layout engine

G.A.L.I.O.N. — General Autonomous Local Intelligence Open Network

A deterministic, state-driven layout engine for the single Galion companion surface. The surface morphs in real time among four modes from the companion's live payload. There are no nested menus and no OS button bars.

Vanilla ES module and CSS. Zero frameworks. Zero external CDNs. Local-first.

## Modes

| Mode | What the surface shows |
|---|---|
| `ambient` | Calm single-line presence, status dot, and clock. Idle default. |
| `chat` | HORBM conversation stream and one input bar. |
| `card` | Knowledge card. Sourced facts up front. Provenance and raw metadata sit behind **Show more**. |
| `action` | One confirmation, or a live progress strip, for a local action such as a timer, a file search, or a system check. |

Mode choice is deterministic:

1. If `payload.mode` is one of the four names, that mode is used.
2. Otherwise an active `action` wins.
3. Otherwise a live `card` wins.
4. Otherwise a live `chat` (open, or with turns) wins.
5. Otherwise the surface stays `ambient`.

The same payload always yields the same mode.

## Files

| File | Role |
|---|---|
| `layout-engine.js` | Payload → mode, DOM mount, apply, destroy. |
| `states.css` | Surface look, morph transitions, reduced-motion. |
| `demo.html` | Offline preview of all four modes. Demo data is labelled. |
| `README.md` | This note. |

## Use

```js
import { createLayoutEngine, resolveMode } from "./layout-engine.js";

const engine = createLayoutEngine(document.getElementById("mount"), {
  onSubmit(text) { /* host handles the turn */ },
  onConfirm() { /* host starts the local action */ },
  onCancel() { /* host drops the action */ },
});

engine.apply({
  presence: "idle",
  chat: {
    open: true,
    turns: [
      { role: "you", text: "What is Galion OS?" },
      { role: "galion", text: "I don't know." },
    ],
  },
});
```

`resolveMode(payload)` returns the mode without touching the DOM.

A miss in chat is the line `I don't know.` A card with `unknown: true` shows the same line. Set `demo: true` on a payload to show the **Demo data** mark on the surface.

The clock uses local time unless `payload.clock` is set.

## Preview

ES modules load from a local static server, not from `file://` in most browsers. From the repository root:

```sh
python3 -m http.server 4173
```

Open `http://127.0.0.1:4173/surfaces/layout-engine/demo.html`.

The preview controls sit outside the companion surface. Keys `1`–`4` switch modes. Escape returns to ambient. Chat replies on this page are demo lines, or `I don't know.`

## Motion

Morphs use short CSS opacity and position transitions. `prefers-reduced-motion: reduce` turns transitions and dot animation off.

## Tokens

Colour, type fallbacks, and the one-dot mark follow `docs/brand/BRANDING-V2.md` in this repository: obsidian `#0A0A0C`, panel `#141418`, hairline `#2C2C33`, text `#F5F5F7`, muted `#A7B6C4`, amber `#F5A524`, violet wash `#7C3AED`, dot `#F5F5F7`. Fonts are the system fallback stack. This folder does not fetch a font or any other host.

## Licence

MIT, the same as this repository. No third-party libraries. Brand tokens and the Galion name belong to Galion Labs.
