# Input adapters

G.A.L.I.O.N. — General Autonomous Local Intelligence Open Network

A small adapter that turns four input styles into one set of companion intents. Zero dependencies. Vanilla ES module. MIT.

**In development.** This folder is a local surface for Galion OS. It is not a shipped image profile.

## Intents

| Intent | Meaning |
|---|---|
| `focus-command` | Move to the command field |
| `submit` | Send the command, or activate the focused card |
| `back` | Clear the command, close details, or step back |
| `next-card` | Move to the next card |
| `prev-card` | Move to the previous card |
| `toggle-details` | Open or close the focused card's details |

The adapter fires a `galion-intent` event on the root. `detail.intent` is one of the names above.

## Input styles

**Desktop / laptop.** `/` focuses the command field. `Enter` submits. `Esc` clears or goes back. Arrow keys step cards. `Space` toggles details when you are not typing.

**Smart TV.** The remote D-pad (`ArrowUp`, `ArrowDown`, `ArrowLeft`, `ArrowRight`) moves spatial focus by geometry. `Enter` or OK submits. `Escape`, `Backspace`, or `BrowserBack` goes back. The focus ring thickens for a 10-foot view.

**Smartwatch.** A `WheelEvent` is treated as crown detents: one detent steps one card. A short press submits. A long press toggles details. `Esc` goes back.

**Phone / touch.** Swipe left for the next card, swipe right for the previous card, swipe up to toggle details, swipe down to go back. A tap on the command field focuses it. A tap on a card submits. A long press toggles details. The surface does not add on-screen buttons for these actions.

`auto` reads pointer, hover, and viewport size and picks a style. That reading is a hint from the browser. It is not a claim about the hardware.

## Files

| File | Role |
|---|---|
| [`input-adapter.js`](input-adapter.js) | The adapter |
| [`focus-ring.css`](focus-ring.css) | Amber focus ring, thicker on TV |
| [`demo.html`](demo.html) | Local page for all four styles |

No third-party code. The adapter uses the browser `KeyboardEvent`, `WheelEvent`, `PointerEvent`, and `CustomEvent` APIs.

## Use

```js
import { createInputAdapter } from "./input-adapter.js";

const adapter = createInputAdapter({
  mode: "auto",
  commandSelector: "[data-galion-command]",
  cardSelector: "[data-galion-card]",
  onIntent(detail) {
    // detail.intent is one of the six names
  },
});
```

Mark the command field with `data-galion-command`. Mark each card with `data-galion-card`. Give cards `tabindex="0"` so TV focus can land on them.

`adapter.setMode("tv")` locks a style. `adapter.getActiveMode()` returns the style in use.

## Demo on this machine

From this folder:

```sh
python3 -m http.server 8765 --bind 127.0.0.1
```

Open [http://127.0.0.1:8765/demo.html](http://127.0.0.1:8765/demo.html).

The page is self-contained. It loads no CDN. Pick Desktop, TV, Watch, or Touch, then use that style. The log lists the intents the adapter actually emitted.

On a laptop you can still try each style: keys for desktop and TV, the wheel for the watch crown, a click for the watch button, and a drag for a swipe.

## Licence

MIT. Free for everybody to download, use, change and share.
