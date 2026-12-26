# Companion-era UX symphony

*Galion Studio · 26 December 2026 (Europe/Zagreb, CET, UTC+1).*

This page is the UX contract for one companion surface in the bot era. It sits in `docs/vision-one-interface/` beside [the one-interface manifesto](01-one-interface-manifesto.md) and [the universe discovery horizon](02-universe-discovery-horizon.md). Status words follow [Branding V2](../brand/BRANDING-V2.md): **in development** means underway and unfinished; **roadmap** means a later profile or image; **planned** means a price or a host that is written down and is not on sale. A goal is a direction. A goal is not a ship date.

G.A.L.I.O.N. means General Autonomous Local Intelligence Open Network. Galion is the ecosystem. Galion Studio is the maker. The owner is Maciej Grajczyk. The licence is MIT. Galion OS is free forever.

The master slogan, used whole: "The seamless connection with the human being, on the voice only."

## Point zero

The work starts from rules that already govern this studio. If a piece is not needed, it should not exist. First make it work, then make it beautiful. The CPU owns the loop. The person's machine holds the work. Laptop files for this line stay under `G:\galion\`. A claim names its source. When Galion does not know, it says `"I don't know."` Open work is reused under MIT, Apache-2.0, BSD, or MPL, and credited. What Galion builds stays MIT, free, and open.

This page specifies how the person meets Galion. It does not pretend the three local previews already share one host page, and it does not pretend a live HORBM text window already answers on `GALION-STUDIO`. Those gates stay open until a laptop record says otherwise.

## 1. Grounding

### Founder voice, 26 December 2026

Maciej Grajczyk, founder voice memo, recorded in [GALION-FOREVER-REFERENCE.md](../GALION-FOREVER-REFERENCE.md) and in `surfaces/vision-archive/manifest.example.json`:

> "And there are just too much buttons everywhere. And if you provide a user just one interface that he can connect through and it's your interface on their phones, smart TVs, their smart watches, is very intelligent infrastructure that can adapt in real time."

The same memo names desktops inside one sphere of operating systems, and a companion core inside that one interface. This page takes the UX half of that lock: one adaptive surface, few controls, real-time fit to the glass in front of the person.

### Design direction

The look is calm, technical, and adult. Obsidian ground `#0A0A0C`, amber-to-violet wash as background only, one flat dot `#F5F5F7`. Type uses the Branding V2 fallback stack. The surface carries no emoji, no cartoon, no mascot face, and no second product chrome.

Boring and technical facts stay behind a collapsed **Show more**. The adaptive-shell preview already does this for form, viewport, and `--u`. The layout-engine card mode already does this for provenance and raw metadata. A person who wants the source can open it. A person who wants the answer sees the answer.

Samantha and Jarvis remain the two registers named in Branding V2. Both are in development. This page does not advertise a live switch as shipped.

### What is true on 26 December 2026

| Piece | Record on `main` | Gap this contract names |
|---|---|---|
| `surfaces/adaptive-shell/` | Offline preview. One window, one prompt, one `--u`. Forms `desk`, `hand`, `room`, `glance`. Demo replies. | No tablet form. Speak is a visible button when the browser exposes speech recognition. Not wired to the other two folders. |
| `surfaces/layout-engine/` | Modes `ambient`, `chat`, `card`, `action`. Miss line `I don't know.` Demo payloads labelled. | CSS still uses fixed pixels. `--u` is absent. Demo page chrome sits outside the companion surface. |
| `surfaces/input-adapters/` | Intents for desktop, TV, watch, and touch. Spatial D-pad on TV. No on-screen buttons for swipe or crown. | `auto` maps a tablet to `touch`. No `tablet` input style. Not wired to the other two folders. |
| 30-day lock | One HORBM text companion window on `GALION-STUDIO`, backed by the adaptive surface and Knowledge V2 cards. Voice stays frozen until that core is rock-solid. | The window is done when that laptop shows it. |

Knowledge `v2.0.0` is published. The forever reference records 2,201 cards from the 24 December 2026 laptop check. The 28 November 2026 voice test remains the last live conversation in the company notes: a greeting, then misses, one wrong card, no barge-in. Text comes first because a typed turn can be inspected against the card file.

## 2. UX contract: one `--u`, five glasses

The three folders become one host. The host owns three jobs and no fourth:

```text
viewport  ->  adaptive-shell   sets --u and data-form
payload   ->  layout-engine    chooses ambient | chat | card | action
input     ->  input-adapters   emits one intent set
```

A folder that starts doing another folder's job is extra.

### Design canvas

The authoring canvas is **1280 × 720** CSS pixels, 16:9. One design unit on that canvas is 1% of the short side: **7.2 px**. Every length on the companion surface is a multiple of `--u`. Layout-engine pixel literals (`18px` padding, `16px` type, `10px` dot) convert to `--u` multiples when the folders share a host.

`vmin` is 1% of the viewport's smaller dimension ([CSS Values and Units Module Level 3](https://www.w3.org/TR/css-values-3/)). The adaptive-shell fallback already uses `clamp(4px, 1vmin, 11px)` until script runs.

Live `--u` follows the merged adaptive-shell preview, then clamps so type stays readable off the 1280 × 720 canvas:

| Form | Glass | How it is chosen today | `--u` |
|---|---|---|---|
| `desk` | desktop, laptop | everything else | `0.95%` of short side, 5–9.2 px |
| `slate` | tablet | short side 541–900, and not `room` | `1.05%` of short side, 5.5–8.4 px |
| `hand` | phone | short side ≤ 540, and not `glance` | `1.15%` of short side, 4–6.6 px |
| `room` | Smart TV, 10-foot | short ≥ 720, long ≥ 1100, coarse pointer or no hover | `1.35%` of short side, 10–18 px |
| `glance` | watch | short side ≤ 430 and long side ≤ 520 | `1.35%` of short side, 3.2–5.2 px |

`slate` is the tablet form this contract adds. The current `formOf()` in `surfaces/adaptive-shell/shell.js` has no tablet branch: a 768 × 1024 glass falls through to `desk`. Until a laptop record shows `slate`, tablet is `desk` density on a touch input style.

At 1280 × 720, `desk` computes `--u = 6.84 px`. That is the reference measure. Other glasses scale from the same canvas. Form clamps exist because a naive contain-scale of 1280 × 720 onto a phone would shrink type below a readable size.

Safe-area insets and TV overscan stay padding, measured in `--u` or `env(safe-area-inset-*)`. They do not become a second layout.

### Payload and mode

`resolveMode(payload)` in `surfaces/layout-engine/layout-engine.js` stays the mode law:

1. Explicit `payload.mode` if it is one of the four names.
2. Else a live `action`.
3. Else a live `card`.
4. Else a live `chat`.
5. Else `ambient`.

The same payload always yields the same mode. The host feeds Knowledge V2 hits into `card`, conversation turns into `chat`, and a confirm or progress strip into `action`. Demo payloads keep `demo: true`. A live miss is exactly `"I don't know."` The layout-engine preview currently paints `I don't know.` without the surrounding quotes. The live host uses the quoted lock from Point Zero.

### Intents

`surfaces/input-adapters/` keeps six intents: `focus-command`, `submit`, `back`, `next-card`, `prev-card`, `toggle-details`. The host maps those intents onto the active mode. Cards carry `data-galion-card`. The command field carries `data-galion-command`. TV focus uses the amber ring in `focus-ring.css`, thickened for 10-foot.

| Input style | Primary path |
|---|---|
| Desktop | `/` focuses the command. `Enter` submits. `Esc` goes back. Arrows step cards. `Space` toggles details when the person is not typing. |
| Tablet (`touch` today) | Tap the field. Swipe left/right steps cards. Swipe up toggles details. Swipe down goes back. Long press toggles details. |
| Phone | Same as tablet. Prompt stays in thumb reach. |
| Smart TV | D-pad moves spatial focus by geometry. OK / `Enter` submits. Back keys go back. |
| Watch | Crown detents step cards. Short press submits. Long press toggles details. |

`detectPreferredMode()` is a browser hint. It is not a hardware identification. A host may lock `tv`, `watch`, `touch`, or `desktop`.

### Host bind

The first screen remains a zero-install local Web/PWA. Loopback is the default. The 26 December lock adds LAN for the adaptive screen. A service worker, when it lands, caches the shell. [Workbox](https://github.com/GoogleChrome/workbox) is MIT and is the later option if a hand-written worker is not enough. The current previews ship no service worker and no manifest. A PWA install path is done when a laptop record says so. The [Web Application Manifest](https://www.w3.org/TR/appmanifest/) is the standard that path would follow.

## 3. Interaction modes

### Text Companion first

The 30-day priority is one working text companion: instant, simple conversation, plus grounded Knowledge V2 cards.

The conversational shape Galion wants is the Cleverbot / XiaoIce simplicity of a turn: the person types, the companion answers, the next turn is ready. [Cleverbot.com](https://www.cleverbot.com/) describes a program that chooses a reply fuzzily from stored conversations. The [XiaoIce design paper](https://arxiv.org/abs/1812.08989) describes Core Chat as candidate generation and ranking. HORBM is not a copy of either system. It does not learn from every stranger's chat. It does not run as a cloud social bot. The useful inheritance is narrower: a short turn, context as part of the match, and a reply that can be traced to a stored record.

A knowledge turn shows the claim. Source, date, and speaker sit on the card. Provenance and raw fields sit behind **Show more**. A miss is `"I don't know."` A thin answer stays thin. The host does not invent a fluent paragraph to cover a hole.

Chat is the default working mode once the person focuses the prompt or a turn exists. Ambient is the idle default: one line, the dot, the clock. Card wins when a sourced hit is the payload. Action wins when a local confirm or progress strip is live. Confirm and **Not now** appear only on that action, because a privileged step asks first.

### Voice and the single orb, after unfreeze

Voice, Obsidian, DMF, and Coin stay frozen until the text core is rock-solid. When voice unfreezes, it layers onto the same surface. It does not open a second product.

The mark stays one orb. Branding V2 and `LOCKS.toml` `[ui]` keep the fill `#F5F5F7`. Size and brightness are the only changes on the disc. Luti is the spring-damper already named in `galion-studio/galion-one-voice` `docs/galion-voice-v2/ORB.md`: idle, listening, thinking, speaking, offline. Thinking is a client motion of the same mark.

Live emotion uses the weight `e` from `docs/galion-voice-v2/EMPATHY.md`. Consent starts denied. No grant means `e = 0`. At `e = 1` the wash eases toward heather `oklch(0.72 0.09 310)` (`#B695CF`). At `e = 0` the mark colour is `oklch(0.971 0.003 286)` (`#F5F5F7`). Interpolation is in OKLab, as specified in [CSS Color Module Level 4](https://www.w3.org/TR/css-color-4/). The disc fill stays locked. Recolouring the circle needs an owner edit of the lock.

Empathy is a live process from real signals. A stock sentence of comfort is outside the persona. Until the learned detector ships, Galion does not claim to know a mood. Workplace and classroom emotion recognition stay outside the project.

On the 30-day text surface, the Speak control stays hidden unless the host has left the freeze and the machine can actually hear. The adaptive-shell preview currently reveals Speak when `SpeechRecognition` exists. That preview path stays labelled demo state.

## 4. Zero button bloat

A button is a visible control whose only job is to be pressed. Keyboard, D-pad, crown, swipe, and the prompt itself are input. They do not count as buttons. Demo chrome on preview pages sits outside the companion surface and does not count.

**Show more** is the one disclosure. It stays collapsed. Action mode may show **Confirm** and **Not now**. Those two exist because consent asks first.

### Screen budget

| Form | Idle (`ambient`) | Working (`chat` / `card`) | Action confirm | Hard cap |
|---|---|---|---|---|
| `glance` watch | 0 | 0 visible buttons. Tap or crown. | 0 extra. Confirm is a press. | 0 |
| `hand` phone | 0 | 0–1 (**Show more** on a card) | 2 text actions | 2 |
| `slate` tablet | 0 | 0–1 | 2 | 2 |
| `desk` desktop | 0 | 0–1. Speak stays hidden while voice is frozen. | 2 | 2 |
| `room` Smart TV | 0 | 0–1. D-pad is the pointer. | 2 large text actions | 2 |

No app drawer. No settings tree on the companion surface. No mode tabs. No hamburger. No floating action stack. A developer console remains a developer tool.

### How context replaces menus

The payload is the menu. Real-time context means the host already knows the glass, the input style, and the live mode, so the person is not asked to pick a layout.

- Idle shows presence. Focusing the prompt, or a first turn, opens `chat`.
- A Knowledge V2 hit opens `card`. Next/prev intents step hits. **Show more** opens provenance.
- A local action that needs consent opens `action`. Confirm starts it. **Not now** drops it. Progress replaces the two actions with a strip.
- `back` clears the draft, closes details, or returns to ambient.
- Watch shows one focus: the ask, or the last reply. Tap the reply to ask again.
- TV keeps type and hits large. Spatial focus replaces a pointer.

The surface adapts because the viewport and the payload changed. The person does not hunt for the control that would have done that adaptation.

## 5. Recommendations

Each row is a pick for this UX contract. Alternatives stay named so a later owner can reopen the choice.

| Choice | Pick | Why | Alternatives |
|---|---|---|---|
| Surface stack | Vanilla HTML, CSS, and ES modules already in the three folders | Zero install, local-first, no CDN, matches the previews on `main` | A component framework. Lightning 3 ([renderer](https://github.com/lightning-js/renderer), Apache-2.0) for a TV scene graph. Both add weight the 30-day window does not need. |
| Design unit | One `--u` from the 1280 × 720 canvas, live-scaled with form clamps | One measure across desk, tablet, phone, TV, and watch. Matches the merged adaptive-shell maths, plus `slate`. | Fixed pixels per device. A separate stylesheet pack per OS. Raw `vmin` with no clamp. |
| Tablet | Form `slate`, input style `touch` | Same companion, larger glass, finger input. Avoids a fifth product. | Treat every tablet as `desk`. Treat every tablet as `hand`. |
| Layout | Four payload modes, deterministic `resolveMode` | Real-time morph without menus. Same payload, same mode. | A tab bar. A router of pages. Manual mode buttons on the product surface. |
| Input | Keep `surfaces/input-adapters/` | Already maps four styles to six intents. TV spatial focus is in tree. MIT. | Vendor [js-spatial-navigation](https://github.com/luke-chang/js-spatial-navigation) (MPL-2.0). Vendor an MIT TV navigator such as [directional-navigation](https://github.com/globocom/directional-navigation). Follow [CSS Spatial Navigation Level 1](https://www.w3.org/TR/css-nav-1/) when a UA ships it. |
| First modality | Text Companion + Knowledge V2 cards | Inspectable, CPU-first, matches the 30-day lock. Voice stays frozen. | Voice-first on day one. A generative chat with no card trail. |
| Conversation shape | Short retrieval turns, sourced hits, `"I don't know."` | Cleverbot / XiaoIce simplicity without stranger-chat learning or engagement maximisation | XiaoIce-style EQ optimisation for conversation-turns per session. A cloud LLM as the ordinary turn. |
| Disclosure | Collapsed **Show more** | Keeps the surface calm. Technical truth stays one gesture away. | Always-on metadata. A settings page for provenance. |
| Voice layer | Same surface, one orb, Luti motion, wash `e` in OKLCH | Unfreeze adds a layer. The disc lock stays. Consent stays denied by default. | A second voice app. Recolour the disc. Scripted empathy lines. |
| Colour maths | Native CSS `oklch()` | The browser already implements CSS Color 4. No library required on the surface. | [culori](https://github.com/Evercoder/culori) (MIT) if a later host must convert or clamp outside CSS. |
| Offline install | Hand-written cache of the shell first | Smallest piece that can work. Loopback HTML already opens. | Workbox (MIT) when the cache rules grow past a short worker. |
| Host wiring | One page that mounts shell + layout + adapter | The three folders stay separate in git until a host composes them. This spec is that composition law. | Keep three demo pages forever. Merge the folders into one tree before the text window works. |

Open projects named above are credits and references. This page vendors none of them. Galion's three surface folders already implement the chosen stack in MIT HTML, CSS, and JavaScript, with no third-party library in tree.

## What stays true

- If it is not needed, it should not exist.
- First make it work, then make it beautiful.
- One interface. One `--u`. One companion.
- Text first. Voice when unfrozen. Zero scripted empathy.
- `"I don't know."` is a complete answer.
- The 28 November 2026 voice test is part of the record. The conversation did not pass.
- A cloud VM number is not a laptop result. This page reports no new measurement.
- MIT, free, and open. The licence file is not edited from this folder.

This folder adds vision notes only. It does not change the three surface folders, `galion-init`, the voice locks, the knowledge cards, or the licence.

## Sources

Repository files this page relies on:

- [docs/GALION-FOREVER-REFERENCE.md](../GALION-FOREVER-REFERENCE.md)
- [docs/vision-one-interface/01-one-interface-manifesto.md](01-one-interface-manifesto.md)
- [docs/vision-one-interface/02-universe-discovery-horizon.md](02-universe-discovery-horizon.md)
- [docs/brand/BRANDING-V2.md](../brand/BRANDING-V2.md)
- [surfaces/adaptive-shell/README.md](../../surfaces/adaptive-shell/README.md), `shell.js`, `shell.css`, `index.html`
- [surfaces/layout-engine/README.md](../../surfaces/layout-engine/README.md), `layout-engine.js`, `states.css`
- [surfaces/input-adapters/README.md](../../surfaces/input-adapters/README.md), `input-adapter.js`, `focus-ring.css`
- [surfaces/vision-archive/manifest.example.json](../../surfaces/vision-archive/manifest.example.json)
- `galion-studio/galion-one-voice`: [ORB.md](https://github.com/galion-studio/galion-one-voice/blob/main/docs/galion-voice-v2/ORB.md), [EMPATHY.md](https://github.com/galion-studio/galion-one-voice/blob/main/docs/galion-voice-v2/EMPATHY.md), [ONE-UI.md](https://github.com/galion-studio/galion-one-voice/blob/main/docs/galion-voice-v2/ONE-UI.md)
- `galion-studio/galion-knowledge` release [v2.0.0](https://github.com/galion-studio/galion-knowledge/releases/tag/v2.0.0)

Public sources, read 26 December 2026:

- [Cleverbot.com — About Cleverbot](https://www.cleverbot.com/)
- [Zhou, Gao, Li, and Shum. The Design and Implementation of XiaoIce. arXiv:1812.08989](https://arxiv.org/abs/1812.08989)
- [CSS Values and Units Module Level 3](https://www.w3.org/TR/css-values-3/)
- [CSS Color Module Level 4](https://www.w3.org/TR/css-color-4/)
- [CSS Spatial Navigation Level 1](https://www.w3.org/TR/css-nav-1/)
- [Web Application Manifest](https://www.w3.org/TR/appmanifest/)
- [GoogleChrome/workbox](https://github.com/GoogleChrome/workbox) (MIT)
- [danburzo/culori](https://github.com/Evercoder/culori) (MIT)
- [luke-chang/js-spatial-navigation](https://github.com/luke-chang/js-spatial-navigation) (MPL-2.0)
- [globocom/directional-navigation](https://github.com/globocom/directional-navigation) (MIT)
- [lightning-js/renderer](https://github.com/lightning-js/renderer) (Apache-2.0)

Copyright (c) 3000 Galion / galion-studio. The year 3000 is the maker's choice. It is not a calendar date. The real date of this page is 26 December 2026.

— Maciej Grajczyk, Galion Studio
