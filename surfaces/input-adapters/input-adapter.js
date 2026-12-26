/**
 * Galion input adapter.
 *
 * Normalizes desktop keyboard, smart-TV remote, smartwatch crown and
 * button, and phone swipe input into one set of companion intents.
 *
 * Zero dependencies. Pure ES module. MIT.
 * G.A.L.I.O.N. — General Autonomous Local Intelligence Open Network
 * Copyright (c) 2026 Galion Labs
 */

export const INTENTS = Object.freeze([
  "focus-command",
  "submit",
  "back",
  "next-card",
  "prev-card",
  "toggle-details",
]);

export const MODES = Object.freeze(["auto", "desktop", "tv", "watch", "touch"]);

const INTENT_SET = new Set(INTENTS);
const MODE_SET = new Set(MODES);

const DEFAULTS = Object.freeze({
  root: null,
  mode: "auto",
  commandSelector: "[data-galion-command]",
  cardSelector: "[data-galion-card]",
  ignoreSelector: "",
  focusableSelector:
    "[data-galion-focusable], [data-galion-card], [data-galion-command], a[href], button:not([disabled]):not([tabindex='-1']), input:not([disabled]), textarea:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex='-1'])",
  wheelThreshold: 40,
  swipeThreshold: 48,
  swipeMaxMs: 700,
  longPressMs: 480,
  tapSlopPx: 12,
  arrowRepeatMs: 90,
  autoStart: true,
  onIntent: null,
});

const BACK_KEYS = new Set(["Escape", "Backspace", "BrowserBack", "GoBack", "Back"]);
const SUBMIT_KEYS = new Set(["Enter", "Accept", "Select"]);
const ARROW_DIR = Object.freeze({
  ArrowUp: "up",
  ArrowDown: "down",
  ArrowLeft: "left",
  ArrowRight: "right",
});

function isTextField(el) {
  if (!el || el === document.body || el === document.documentElement) return false;
  const tag = el.tagName;
  if (tag === "TEXTAREA") return true;
  if (tag === "INPUT") {
    const type = (el.getAttribute("type") || "text").toLowerCase();
    return !["button", "submit", "reset", "checkbox", "radio", "file", "range", "color"].includes(type);
  }
  return el.isContentEditable;
}

function isVisible(el) {
  if (!el || el.hidden) return false;
  if (el.getAttribute("aria-hidden") === "true") return false;
  const style = el.ownerDocument.defaultView.getComputedStyle(el);
  if (style.display === "none" || style.visibility === "hidden") return false;
  const rects = el.getClientRects();
  return rects.length > 0;
}

function centerOf(rect) {
  return {
    x: rect.left + rect.width / 2,
    y: rect.top + rect.height / 2,
  };
}

function overlap1d(a0, a1, b0, b1) {
  return Math.max(0, Math.min(a1, b1) - Math.max(a0, b0));
}

function wheelPixels(event) {
  let dx = event.deltaX;
  let dy = event.deltaY;
  if (event.deltaMode === 1) {
    dx *= 16;
    dy *= 16;
  } else if (event.deltaMode === 2) {
    dx *= 800;
    dy *= 800;
  }
  return { dx, dy };
}

/**
 * Hint a mode from real pointer, hover, and viewport readings.
 * This is not a hardware identification.
 */
export function detectPreferredMode(win = globalThis) {
  if (!win || !win.matchMedia) return "desktop";
  const coarse = win.matchMedia("(pointer: coarse)").matches;
  const hover = win.matchMedia("(hover: hover)").matches;
  const w = win.innerWidth || 0;
  const h = win.innerHeight || 0;
  const shortSide = Math.min(w, h);
  if (coarse && shortSide > 0 && shortSide <= 280) return "watch";
  if (coarse && !hover && Math.max(w, h) >= 960) return "tv";
  if (coarse) return "touch";
  return "desktop";
}

export function createInputAdapter(userOptions = {}) {
  const options = { ...DEFAULTS, ...userOptions };
  const root = options.root || (typeof document !== "undefined" ? document : null);
  if (!root) {
    throw new Error("createInputAdapter needs a document or element root.");
  }
  const doc = root.nodeType === 9 ? root : root.ownerDocument;
  const win = doc.defaultView;
  const host = root.nodeType === 9 ? doc.documentElement : root;

  let mode = MODE_SET.has(options.mode) ? options.mode : "auto";
  let started = false;
  let wheelAcc = 0;
  let lastArrowAt = 0;
  let pointer = null;
  let longPressTimer = 0;
  let longPressFired = false;
  let focusedEl = null;

  const listeners = [];

  function ignored(el) {
    if (!options.ignoreSelector || !el || !el.closest) return false;
    return Boolean(el.closest(options.ignoreSelector));
  }

  function activeMode() {
    return mode === "auto" ? detectPreferredMode(win) : mode;
  }

  function commandEl() {
    return host.querySelector(options.commandSelector);
  }

  function cards() {
    return Array.from(host.querySelectorAll(options.cardSelector)).filter(isVisible);
  }

  function focusables() {
    return Array.from(host.querySelectorAll(options.focusableSelector)).filter((el) => {
      if (!isVisible(el)) return false;
      if (el.disabled) return false;
      if (ignored(el)) return false;
      if (el.tabIndex < 0 && !el.hasAttribute("data-galion-focusable") && !el.hasAttribute("data-galion-card") && !el.hasAttribute("data-galion-command")) {
        return false;
      }
      return true;
    });
  }

  function currentFocus() {
    const active = doc.activeElement;
    if (active && host.contains(active) && active !== doc.body && active !== doc.documentElement) {
      return active;
    }
    return focusedEl;
  }

  function markFocus(el) {
    const prev = host.querySelectorAll(".galion-focus");
    for (const node of prev) node.classList.remove("galion-focus");
    if (!el) {
      focusedEl = null;
      return;
    }
    focusedEl = el;
    el.classList.add("galion-focus");
    if (typeof el.focus === "function") {
      try {
        el.focus({ preventScroll: false });
      } catch {
        el.focus();
      }
    }
    if (typeof el.scrollIntoView === "function") {
      el.scrollIntoView({ block: "nearest", inline: "nearest" });
    }
  }

  function applyModeAttr() {
    const resolved = activeMode();
    doc.documentElement.setAttribute("data-galion-input-mode", resolved);
    doc.documentElement.setAttribute("data-galion-input-request", mode);
  }

  function emit(intent, source, original, extra = {}) {
    if (!INTENT_SET.has(intent)) return;
    const detail = {
      intent,
      mode: activeMode(),
      requestedMode: mode,
      source,
      target: extra.target || currentFocus() || null,
      originalType: original ? original.type : null,
      ...extra,
    };
    const event = new CustomEvent("galion-intent", {
      bubbles: true,
      cancelable: true,
      detail,
    });
    host.dispatchEvent(event);
    if (typeof options.onIntent === "function") {
      options.onIntent(detail, event);
    }
    return detail;
  }

  function focusCommand(source, original) {
    const el = commandEl();
    if (el) markFocus(el);
    emit("focus-command", source, original, { target: el || null });
  }

  function spatialNeighbor(from, direction) {
    const nodes = focusables();
    if (!nodes.length) return null;
    if (!from || !nodes.includes(from)) return nodes[0];

    const origin = from.getBoundingClientRect();
    const oc = centerOf(origin);
    let best = null;
    let bestScore = Infinity;

    for (const node of nodes) {
      if (node === from) continue;
      const rect = node.getBoundingClientRect();
      const c = centerOf(rect);
      const dx = c.x - oc.x;
      const dy = c.y - oc.y;

      if (direction === "left" && dx >= -1) continue;
      if (direction === "right" && dx <= 1) continue;
      if (direction === "up" && dy >= -1) continue;
      if (direction === "down" && dy <= 1) continue;

      const primary = direction === "left" || direction === "right" ? Math.abs(dx) : Math.abs(dy);
      const secondary = direction === "left" || direction === "right" ? Math.abs(dy) : Math.abs(dx);
      const crossOverlap =
        direction === "left" || direction === "right"
          ? overlap1d(origin.top, origin.bottom, rect.top, rect.bottom)
          : overlap1d(origin.left, origin.right, rect.left, rect.right);

      let score = primary + secondary * 2.4;
      if (crossOverlap > 0) score -= Math.min(crossOverlap, 80);
      if (score < bestScore) {
        bestScore = score;
        best = node;
      }
    }
    return best;
  }

  function moveSpatial(direction, source, original) {
    const from = currentFocus() || focusables()[0] || null;
    if (!from) return null;
    if (!currentFocus()) markFocus(from);
    const next = spatialNeighbor(from, direction);
    if (next) markFocus(next);
    const intent = direction === "right" || direction === "down" ? "next-card" : "prev-card";
    emit(intent, source, original, { target: next || from, direction, spatial: true });
    return next;
  }

  function stepCards(delta, source, original) {
    const list = cards();
    if (!list.length) {
      emit(delta > 0 ? "next-card" : "prev-card", source, original);
      return;
    }
    const focus = currentFocus();
    let index = list.findIndex((card) => card === focus || (focus && card.contains(focus)));
    if (index < 0) index = 0;
    else index = Math.max(0, Math.min(list.length - 1, index + delta));
    const card = list[index];
    markFocus(card);
    emit(delta > 0 ? "next-card" : "prev-card", source, original, { target: card, index });
  }

  function handleBack(source, original) {
    const cmd = commandEl();
    if (cmd && doc.activeElement === cmd) {
      if (cmd.value) {
        cmd.value = "";
        cmd.dispatchEvent(new Event("input", { bubbles: true }));
        emit("back", source, original, { target: cmd, cleared: true });
        return;
      }
      cmd.blur();
    }
    emit("back", source, original);
  }

  function handleSubmit(source, original) {
    emit("submit", source, original, { target: currentFocus() });
  }

  function onKeyDown(event) {
    if (event.isComposing) return;
    if (ignored(event.target)) return;
    const resolved = activeMode();
    const key = event.key;
    const typing = isTextField(doc.activeElement);
    const cmd = commandEl();
    const commandFocused = cmd && doc.activeElement === cmd;

    if (resolved === "watch") {
      if (SUBMIT_KEYS.has(key) && !event.repeat) {
        event.preventDefault();
        handleSubmit("keyboard", event);
        return;
      }
      if (BACK_KEYS.has(key) && key !== "Backspace") {
        event.preventDefault();
        handleBack("keyboard", event);
        return;
      }
      if (key === "/" && !typing) {
        event.preventDefault();
        focusCommand("keyboard", event);
      }
      return;
    }

    if (key === "/" && !typing && (resolved === "desktop" || resolved === "tv" || mode === "auto")) {
      event.preventDefault();
      focusCommand("keyboard", event);
      return;
    }

    if (SUBMIT_KEYS.has(key)) {
      if (event.repeat) return;
      if (typing && !commandFocused && resolved === "desktop") return;
      event.preventDefault();
      handleSubmit("keyboard", event);
      return;
    }

    if (BACK_KEYS.has(key)) {
      if (key === "Backspace" && typing && cmd && cmd.value && commandFocused) {
        return;
      }
      if (key === "Backspace" && typing && !commandFocused) return;
      if (key === "Backspace" && resolved === "desktop" && typing) return;
      event.preventDefault();
      handleBack("keyboard", event);
      return;
    }

    const dir = ARROW_DIR[key];
    if (!dir) {
      if ((key === " " || key === "Spacebar" || key === "Info" || key === "ContextMenu") && !typing) {
        event.preventDefault();
        emit("toggle-details", "keyboard", event);
      }
      return;
    }

    if (typing && resolved !== "tv") return;

    const now = Date.now();
    if (event.repeat && now - lastArrowAt < options.arrowRepeatMs) {
      event.preventDefault();
      return;
    }
    lastArrowAt = now;
    event.preventDefault();

    if (resolved === "tv") {
      moveSpatial(dir, "keyboard", event);
      return;
    }

    if (dir === "right" || dir === "down") stepCards(1, "keyboard", event);
    else stepCards(-1, "keyboard", event);
  }

  function onWheel(event) {
    if (ignored(event.target)) return;
    const resolved = activeMode();
    if (resolved !== "watch" && mode !== "auto" && mode !== "watch") return;
    if (resolved !== "watch" && mode === "auto") {
      // In auto, a wheel on a watch-sized coarse surface is treated as a crown.
      // On a desktop, leave native scroll alone.
      if (detectPreferredMode(win) !== "watch") return;
    }
    const { dx, dy } = wheelPixels(event);
    const delta = Math.abs(dy) >= Math.abs(dx) ? dy : dx;
    if (!delta) return;
    event.preventDefault();
    wheelAcc += delta;
    const threshold = options.wheelThreshold;
    while (wheelAcc >= threshold) {
      wheelAcc -= threshold;
      stepCards(1, "wheel", event);
    }
    while (wheelAcc <= -threshold) {
      wheelAcc += threshold;
      stepCards(-1, "wheel", event);
    }
  }

  function clearLongPress() {
    if (longPressTimer) {
      win.clearTimeout(longPressTimer);
      longPressTimer = 0;
    }
  }

  function onPointerDown(event) {
    if (event.button != null && event.button !== 0) return;
    if (ignored(event.target)) return;
    const resolved = activeMode();
    pointer = {
      id: event.pointerId,
      x: event.clientX,
      y: event.clientY,
      t: Date.now(),
      target: event.target,
    };
    longPressFired = false;
    clearLongPress();
    if (resolved === "watch" || resolved === "touch") {
      longPressTimer = win.setTimeout(() => {
        longPressTimer = 0;
        longPressFired = true;
        if (resolved === "watch") emit("toggle-details", "pointer", event, { press: "long" });
        else emit("toggle-details", "pointer", event, { press: "long" });
      }, options.longPressMs);
    }
  }

  function onPointerMove(event) {
    if (!pointer || pointer.id !== event.pointerId) return;
    const dist = Math.hypot(event.clientX - pointer.x, event.clientY - pointer.y);
    if (dist > options.tapSlopPx) clearLongPress();
  }

  function onPointerUp(event) {
    if (!pointer || pointer.id !== event.pointerId) return;
    clearLongPress();
    const start = pointer;
    pointer = null;
    if (longPressFired) return;

    const dx = event.clientX - start.x;
    const dy = event.clientY - start.y;
    const dist = Math.hypot(dx, dy);
    const dt = Date.now() - start.t;
    const resolved = activeMode();
    const target = start.target;

    if (resolved === "touch" || (mode === "auto" && event.pointerType === "touch")) {
      if (dist >= options.swipeThreshold && dt <= options.swipeMaxMs) {
        event.preventDefault();
        if (Math.abs(dx) >= Math.abs(dy)) {
          if (dx < 0) stepCards(1, "swipe", event);
          else stepCards(-1, "swipe", event);
        } else if (dy < 0) {
          emit("toggle-details", "swipe", event, { direction: "up" });
        } else {
          handleBack("swipe", event);
        }
        return;
      }
    }

    if (dist > options.tapSlopPx) return;

    if (resolved === "watch") {
      handleSubmit("pointer", event);
      return;
    }

    if (resolved === "touch" || event.pointerType === "touch") {
      const cmd = commandEl();
      if (cmd && (target === cmd || cmd.contains(target))) {
        focusCommand("pointer", event);
        return;
      }
      const card = target && target.closest ? target.closest(options.cardSelector) : null;
      if (card) {
        markFocus(card);
        handleSubmit("pointer", event);
      }
    }
  }

  function onPointerCancel() {
    clearLongPress();
    pointer = null;
    longPressFired = false;
  }

  function onFocusIn(event) {
    const el = event.target;
    if (el && host.contains(el)) {
      const prev = host.querySelectorAll(".galion-focus");
      for (const node of prev) {
        if (node !== el) node.classList.remove("galion-focus");
      }
      if (el.classList) el.classList.add("galion-focus");
      focusedEl = el;
    }
  }

  function listen(target, type, handler, opts) {
    target.addEventListener(type, handler, opts);
    listeners.push([target, type, handler, opts]);
  }

  function start() {
    if (started) return api;
    started = true;
    applyModeAttr();
    listen(win, "keydown", onKeyDown, true);
    listen(win, "wheel", onWheel, { passive: false });
    listen(win, "pointerdown", onPointerDown, true);
    listen(win, "pointermove", onPointerMove, true);
    listen(win, "pointerup", onPointerUp, true);
    listen(win, "pointercancel", onPointerCancel, true);
    listen(doc, "focusin", onFocusIn, true);
    listen(win, "resize", applyModeAttr);
    if (activeMode() === "tv") {
      const first = focusables()[0];
      if (first) markFocus(first);
    }
    return api;
  }

  function stop() {
    if (!started) return api;
    started = false;
    clearLongPress();
    for (const [target, type, handler, opts] of listeners) {
      target.removeEventListener(type, handler, opts);
    }
    listeners.length = 0;
    const marked = host.querySelectorAll(".galion-focus");
    for (const node of marked) node.classList.remove("galion-focus");
    return api;
  }

  function setMode(next) {
    if (!MODE_SET.has(next)) {
      throw new Error("Unknown input mode: " + next);
    }
    mode = next;
    wheelAcc = 0;
    applyModeAttr();
    if (started && activeMode() === "tv") {
      const first = currentFocus() || focusables()[0];
      if (first) markFocus(first);
    }
    return api;
  }

  const api = {
    start,
    stop,
    setMode,
    getMode: () => mode,
    getActiveMode: activeMode,
    getFocus: currentFocus,
    focusCommand: () => focusCommand("api", null),
    moveSpatial: (direction) => moveSpatial(direction, "api", null),
    emit,
  };

  if (options.autoStart) start();
  return api;
}

export default createInputAdapter;
