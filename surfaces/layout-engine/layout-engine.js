/**
 * Galion companion layout engine.
 * One surface, four modes, driven only by the live payload.
 * Vanilla ES module. No framework, no network, no third-party code.
 *
 * MIT — Galion Labs, 2026.
 */

export const MODES = Object.freeze(["ambient", "chat", "card", "action"]);

const PRESENCE_LINE = Object.freeze({
  idle: "Here.",
  listening: "Listening.",
  speaking: "Speaking.",
  working: "Working.",
});

const MODE_SET = new Set(MODES);

/**
 * Deterministic mode from a companion payload.
 * An explicit `mode` wins. Otherwise: action, then card, then chat, then ambient.
 * @param {unknown} payload
 * @returns {"ambient"|"chat"|"card"|"action"}
 */
export function resolveMode(payload) {
  if (!payload || typeof payload !== "object") return "ambient";
  const explicit = payload.mode;
  if (typeof explicit === "string" && MODE_SET.has(explicit)) return explicit;
  if (isLiveAction(payload.action)) return "action";
  if (isLiveCard(payload.card)) return "card";
  if (isLiveChat(payload.chat)) return "chat";
  return "ambient";
}

function isLiveAction(action) {
  if (!action || typeof action !== "object") return false;
  if (action.active === false) return false;
  return Boolean(action.title || action.kind || action.detail);
}

function isLiveCard(card) {
  if (!card || typeof card !== "object") return false;
  if (card.unknown === true) return true;
  if (typeof card.title === "string" && card.title.trim()) return true;
  return Array.isArray(card.facts) && card.facts.length > 0;
}

function isLiveChat(chat) {
  if (!chat || typeof chat !== "object") return false;
  if (chat.open === true) return true;
  return Array.isArray(chat.turns) && chat.turns.length > 0;
}

function text(value, fallback = "") {
  if (value == null) return fallback;
  return String(value);
}

function clamp01(n) {
  const x = Number(n);
  if (!Number.isFinite(x)) return 0;
  if (x < 0) return 0;
  if (x > 1) return 1;
  return x;
}

function presenceOf(payload) {
  const p = payload && payload.presence;
  if (p === "listening" || p === "speaking" || p === "working" || p === "idle") {
    return p;
  }
  return "idle";
}

function formatClock(value) {
  const date = value instanceof Date ? value : value ? new Date(value) : new Date();
  if (Number.isNaN(date.getTime())) return "";
  return date.toLocaleTimeString(undefined, {
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  });
}

function el(tag, className, attrs) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (attrs) {
    for (const [key, val] of Object.entries(attrs)) {
      if (val == null || val === false) continue;
      if (key === "text") node.textContent = val;
      else if (val === true) node.setAttribute(key, "");
      else node.setAttribute(key, String(val));
    }
  }
  return node;
}

function setText(node, value) {
  const next = text(value);
  if (node.textContent !== next) node.textContent = next;
}

/**
 * Mount the companion surface on `root` and return a live controller.
 *
 * @param {HTMLElement} root
 * @param {{
 *   onSubmit?: (text: string) => void,
 *   onConfirm?: () => void,
 *   onCancel?: () => void,
 *   clock?: boolean,
 * }} [options]
 */
export function createLayoutEngine(root, options = {}) {
  if (!root || !(root instanceof HTMLElement)) {
    throw new TypeError("createLayoutEngine needs a root element");
  }

  const onSubmit = typeof options.onSubmit === "function" ? options.onSubmit : null;
  const onConfirm = typeof options.onConfirm === "function" ? options.onConfirm : null;
  const onCancel = typeof options.onCancel === "function" ? options.onCancel : null;
  const liveClock = options.clock !== false;

  const surface = el("section", "galion-surface", {
    "data-mode": "ambient",
    "data-presence": "idle",
    "data-demo": "false",
    "aria-label": "Galion",
  });

  const demoFlag = el("p", "galion-demo-flag", {
    hidden: true,
    text: "Demo data",
  });

  const paneAmbient = buildAmbient();
  const paneChat = buildChat();
  const paneCard = buildCard();
  const paneAction = buildAction();

  surface.append(demoFlag, paneAmbient.root, paneChat.root, paneCard.root, paneAction.root);
  root.replaceChildren(surface);

  let payload = { mode: "ambient", presence: "idle" };
  let mode = "ambient";
  let localDraft = "";
  let cardOpen = false;
  let clockTimer = 0;
  let destroyed = false;

  paneChat.form.addEventListener("submit", onChatSubmit);
  paneChat.input.addEventListener("input", onDraftInput);
  paneCard.more.addEventListener("click", onShowMore);
  paneAction.confirm.addEventListener("click", onActionConfirm);
  paneAction.cancel.addEventListener("click", onActionCancel);

  apply(payload);
  startClock();

  function startClock() {
    stopClock();
    if (!liveClock) return;
    clockTimer = window.setInterval(() => {
      if (destroyed) return;
      if (payload && payload.clock) return;
      paintClock();
    }, 1000);
  }

  function stopClock() {
    if (clockTimer) {
      window.clearInterval(clockTimer);
      clockTimer = 0;
    }
  }

  function paintClock() {
    const stamp = payload && payload.clock ? payload.clock : new Date();
    setText(paneAmbient.clock, formatClock(stamp));
  }

  function onDraftInput() {
    localDraft = paneChat.input.value;
  }

  function onChatSubmit(event) {
    event.preventDefault();
    const value = paneChat.input.value.trim();
    if (!value) return;
    localDraft = "";
    paneChat.input.value = "";
    if (onSubmit) onSubmit(value);
  }

  function onShowMore() {
    cardOpen = !cardOpen;
    paintCardMore();
  }

  function onActionConfirm() {
    if (onConfirm) onConfirm();
  }

  function onActionCancel() {
    if (onCancel) onCancel();
  }

  function paintCardMore() {
    paneCard.more.setAttribute("aria-expanded", cardOpen ? "true" : "false");
    setText(paneCard.more, cardOpen ? "Show less" : "Show more");
    paneCard.behind.hidden = !cardOpen;
  }

  function apply(next) {
    if (destroyed) return mode;
    payload = next && typeof next === "object" ? next : {};
    const prev = mode;
    mode = resolveMode(payload);
    const presence = presenceOf(payload);

    surface.dataset.mode = mode;
    surface.dataset.presence = presence;
    const isDemo = payload.demo === true;
    demoFlag.hidden = !isDemo;
    surface.dataset.demo = isDemo ? "true" : "false";

    paintAmbient(presence);
    paintChat();
    paintCard();
    paintAction();
    setPaneState(prev, mode);

    if (mode === "chat" && prev !== "chat") {
      paneChat.input.focus({ preventScroll: true });
    }
    return mode;
  }

  function setPaneState(prev, next) {
    const panes = [
      ["ambient", paneAmbient.root],
      ["chat", paneChat.root],
      ["card", paneCard.root],
      ["action", paneAction.root],
    ];
    for (const [name, pane] of panes) {
      const active = name === next;
      pane.classList.toggle("is-active", active);
      pane.setAttribute("aria-hidden", active ? "false" : "true");
      if ("inert" in pane) pane.inert = !active;
    }
    if (prev !== next) {
      surface.dataset.from = prev;
    }
  }

  function paintAmbient(presence) {
    setText(paneAmbient.line, text(payload.status, PRESENCE_LINE[presence]));
    paintClock();
    paneAmbient.dot.dataset.presence = presence;
  }

  function paintChat() {
    const chat = payload.chat && typeof payload.chat === "object" ? payload.chat : {};
    const turns = Array.isArray(chat.turns) ? chat.turns : [];
    const frag = document.createDocumentFragment();
    for (const turn of turns) {
      if (!turn || typeof turn !== "object") continue;
      const role = turn.role === "you" ? "you" : "galion";
      const row = el("article", "galion-turn", { "data-role": role });
      const who = el("p", "galion-turn-who", {
        text: role === "you" ? "You" : "Galion",
      });
      const body = el("p", "galion-turn-text", { text: text(turn.text) });
      row.append(who, body);
      frag.append(row);
    }
    paneChat.stream.replaceChildren(frag);
    paneChat.stream.scrollTop = paneChat.stream.scrollHeight;

    const placeholder = text(chat.placeholder, "Ask Galion");
    if (paneChat.input.placeholder !== placeholder) {
      paneChat.input.placeholder = placeholder;
    }
    if (typeof chat.draft === "string") {
      localDraft = chat.draft;
    }
    if (paneChat.input.value !== localDraft) {
      paneChat.input.value = localDraft;
    }
  }

  function paintCard() {
    const card = payload.card && typeof payload.card === "object" ? payload.card : {};
    const unknown = card.unknown === true;
    setText(paneCard.title, unknown ? "I don't know." : text(card.title, "Card"));

    const facts = unknown
      ? []
      : Array.isArray(card.facts)
        ? card.facts.map((f) => text(f)).filter(Boolean)
        : [];
    const factFrag = document.createDocumentFragment();
    for (const fact of facts) {
      factFrag.append(el("li", "galion-fact", { text: fact }));
    }
    paneCard.facts.replaceChildren(factFrag);
    paneCard.facts.hidden = facts.length === 0;

    const sourceBits = [];
    if (card.source) sourceBits.push(text(card.source));
    if (card.date) sourceBits.push(text(card.date));
    if (card.speaker) sourceBits.push(text(card.speaker));
    setText(paneCard.source, sourceBits.join(" · "));
    paneCard.source.hidden = sourceBits.length === 0;

    const provenance = formatMeta(card.provenance);
    const raw = formatMeta(card.raw);
    setText(paneCard.provenance, provenance);
    setText(paneCard.raw, raw);
    paneCard.provenanceWrap.hidden = !provenance;
    paneCard.rawWrap.hidden = !raw;
    const hasBehind = Boolean(provenance || raw);
    paneCard.more.hidden = !hasBehind;
    if (!hasBehind) cardOpen = false;
    paintCardMore();
  }

  function paintAction() {
    const action = payload.action && typeof payload.action === "object" ? payload.action : {};
    const kind = action.kind === "progress" ? "progress" : "confirm";
    paneAction.root.dataset.kind = kind;
    setText(paneAction.title, text(action.title, kind === "progress" ? "Working." : "Confirm"));
    setText(paneAction.detail, text(action.detail));
    paneAction.detail.hidden = !action.detail;

    const progress = clamp01(action.progress);
    const pct = Math.round(progress * 100);
    paneAction.meter.hidden = kind !== "progress";
    paneAction.meterFill.style.width = `${pct}%`;
    paneAction.meter.setAttribute("aria-valuenow", String(pct));
    setText(paneAction.meterLabel, `${pct}%`);

    const showConfirm = kind === "confirm";
    paneAction.confirm.hidden = !showConfirm;
    paneAction.cancel.hidden = !showConfirm;
    setText(paneAction.confirm, text(action.confirmLabel, "Confirm"));
    setText(paneAction.cancel, text(action.cancelLabel, "Not now"));
  }

  function destroy() {
    if (destroyed) return;
    destroyed = true;
    stopClock();
    paneChat.form.removeEventListener("submit", onChatSubmit);
    paneChat.input.removeEventListener("input", onDraftInput);
    paneCard.more.removeEventListener("click", onShowMore);
    paneAction.confirm.removeEventListener("click", onActionConfirm);
    paneAction.cancel.removeEventListener("click", onActionCancel);
    root.replaceChildren();
  }

  return {
    apply,
    getMode: () => mode,
    getPayload: () => payload,
    destroy,
    surface,
  };
}

function formatMeta(value) {
  if (value == null || value === "") return "";
  if (typeof value === "string") return value;
  try {
    return JSON.stringify(value, null, 2);
  } catch {
    return String(value);
  }
}

function buildAmbient() {
  const root = el("div", "galion-pane galion-pane-ambient is-active", {
    "data-pane": "ambient",
  });
  const row = el("div", "galion-ambient-row");
  const dot = el("span", "galion-dot", {
    "data-presence": "idle",
    "aria-hidden": "true",
  });
  const line = el("p", "galion-ambient-line", {
    role: "status",
    text: "Here.",
  });
  const clock = el("time", "galion-clock", { text: formatClock(new Date()) });
  row.append(dot, line, clock);
  root.append(row);
  return { root, dot, line, clock };
}

function buildChat() {
  const root = el("div", "galion-pane galion-pane-chat", {
    "data-pane": "chat",
    "aria-hidden": "true",
  });
  const stream = el("div", "galion-stream", {
    role: "log",
    "aria-live": "polite",
    "aria-relevant": "additions",
    "aria-label": "Conversation",
  });
  const form = el("form", "galion-input-bar", { autocomplete: "off" });
  const label = el("label", "galion-sr", { for: "galion-chat-input", text: "Ask Galion" });
  const input = el("input", "galion-input", {
    id: "galion-chat-input",
    type: "text",
    name: "q",
    placeholder: "Ask Galion",
    maxlength: "2000",
    enterkeyhint: "send",
  });
  form.append(label, input);
  root.append(stream, form);
  return { root, stream, form, input };
}

function buildCard() {
  const root = el("div", "galion-pane galion-pane-card", {
    "data-pane": "card",
    "aria-hidden": "true",
  });
  const title = el("h2", "galion-card-title");
  const facts = el("ul", "galion-facts");
  const source = el("p", "galion-card-source");
  const more = el("button", "galion-more", {
    type: "button",
    "aria-expanded": "false",
    text: "Show more",
  });
  const behind = el("div", "galion-card-behind", { hidden: true });
  const provenance = el("pre", "galion-meta-body");
  const raw = el("pre", "galion-meta-body");
  const provenanceWrap = el("div", "galion-meta-block");
  provenanceWrap.append(el("p", "galion-meta-label", { text: "Provenance" }), provenance);
  const rawWrap = el("div", "galion-meta-block");
  rawWrap.append(el("p", "galion-meta-label", { text: "Raw" }), raw);
  behind.append(provenanceWrap, rawWrap);
  root.append(title, facts, source, more, behind);
  return {
    root,
    title,
    facts,
    source,
    more,
    behind,
    provenanceWrap,
    rawWrap,
    provenance,
    raw,
  };
}

function buildAction() {
  const root = el("div", "galion-pane galion-pane-action", {
    "data-pane": "action",
    "data-kind": "confirm",
    "aria-hidden": "true",
  });
  const title = el("p", "galion-action-title", { role: "status" });
  const detail = el("p", "galion-action-detail");
  const meter = el("div", "galion-meter", {
    role: "progressbar",
    "aria-valuemin": "0",
    "aria-valuemax": "100",
    "aria-valuenow": "0",
    hidden: true,
  });
  const meterFill = el("span", "galion-meter-fill");
  meter.append(meterFill);
  const meterLabel = el("p", "galion-meter-label");
  const row = el("div", "galion-action-row");
  const confirm = el("button", "galion-text-action", { type: "button", text: "Confirm" });
  const cancel = el("button", "galion-text-action galion-text-quiet", {
    type: "button",
    text: "Not now",
  });
  row.append(confirm, cancel);
  root.append(title, detail, meter, meterLabel, row);
  return { root, title, detail, meter, meterFill, meterLabel, confirm, cancel, row };
}

export default createLayoutEngine;
