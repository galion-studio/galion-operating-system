/* SPDX-License-Identifier: MIT */
/* Copyright (c) 2026 Galion Labs
   Offline companion preview. Metrics set --u and the form. Replies are demo state. */

(function () {
  "use strict";

  var root = document.documentElement;
  var shell = document.getElementById("shell");
  var formEl = document.getElementById("bar");
  var promptEl = document.getElementById("prompt");
  var replyEl = document.getElementById("reply");
  var speakEl = document.getElementById("speak");
  var factForm = document.getElementById("fact-form");
  var factView = document.getElementById("fact-view");
  var factUnit = document.getElementById("fact-unit");

  var Speech = window.SpeechRecognition || window.webkitSpeechRecognition;
  var recognising = false;

  function clamp(n, lo, hi) {
    if (n < lo) return lo;
    if (n > hi) return hi;
    return n;
  }

  function formOf(w, h) {
    var shortSide = Math.min(w, h);
    var longSide = Math.max(w, h);
    var coarse = window.matchMedia("(pointer: coarse)").matches;
    var hoverNone = window.matchMedia("(hover: none)").matches;

    if (shortSide <= 430 && longSide <= 520) return "glance";
    if (shortSide >= 720 && longSide >= 1100 && (coarse || hoverNone)) return "room";
    if (shortSide <= 540) return "hand";
    return "desk";
  }

  function unitFor(form, shortSide) {
    var raw = shortSide / 100;
    if (form === "glance") return clamp(raw * 1.35, 3.2, 5.2);
    if (form === "hand") return clamp(raw * 1.15, 4, 6.6);
    if (form === "room") return clamp(raw * 1.35, 10, 18);
    return clamp(raw * 0.95, 5, 9.2);
  }

  function measure() {
    var box = shell.getBoundingClientRect();
    var w = Math.round(window.innerWidth || box.width);
    var h = Math.round(window.innerHeight || box.height);
    var shortSide = Math.min(w, h);
    var form = formOf(w, h);
    var unit = unitFor(form, shortSide);
    var round = form === "glance" && Math.abs(w - h) / Math.max(w, h) < 0.08;

    root.style.setProperty("--u", unit.toFixed(2) + "px");
    root.setAttribute("data-form", form);
    root.setAttribute("data-round", round ? "yes" : "no");
    if (form !== "glance") root.removeAttribute("data-focus");
    else if (!root.getAttribute("data-focus")) root.setAttribute("data-focus", "ask");

    factForm.textContent = form;
    factView.textContent = w + " × " + h + " CSS px";
    factUnit.textContent = unit.toFixed(2) + " px  (--u)";
  }

  function setReply(text) {
    replyEl.textContent = text;
    if (root.getAttribute("data-form") === "glance") {
      root.setAttribute("data-focus", "reply");
    }
  }

  function demoReply(ask) {
    return "Demo state. This preview does not call Hermes. You asked: " + ask;
  }

  function submitAsk(raw) {
    var ask = String(raw || "").replace(/\s+/g, " ").trim();
    if (!ask) return;
    promptEl.value = "";
    setReply(demoReply(ask));
  }

  formEl.addEventListener("submit", function (event) {
    event.preventDefault();
    submitAsk(promptEl.value);
  });

  promptEl.addEventListener("keydown", function (event) {
    if (event.key === "Escape") {
      promptEl.value = "";
      replyEl.textContent = "Type or speak. This preview stays on this machine.";
      if (root.getAttribute("data-form") === "glance") {
        root.setAttribute("data-focus", "ask");
      }
    }
  });

  shell.addEventListener("click", function (event) {
    if (root.getAttribute("data-form") !== "glance") return;
    if (event.target === promptEl) return;
    var focus = root.getAttribute("data-focus");
    if (focus === "reply") {
      root.setAttribute("data-focus", "ask");
      promptEl.focus();
    }
  });

  if (Speech) {
    speakEl.hidden = false;
    speakEl.addEventListener("click", function () {
      if (recognising) return;
      var rec = new Speech();
      rec.lang = document.documentElement.lang || "en";
      rec.interimResults = false;
      rec.maxAlternatives = 1;
      recognising = true;
      speakEl.textContent = "Listening";
      rec.onresult = function (event) {
        var said = event.results[0] && event.results[0][0] && event.results[0][0].transcript;
        submitAsk(said);
      };
      rec.onerror = function () {
        setReply("Demo state. Speech did not start on this machine.");
      };
      rec.onend = function () {
        recognising = false;
        speakEl.textContent = "Speak";
      };
      try {
        rec.start();
      } catch (err) {
        recognising = false;
        speakEl.textContent = "Speak";
        setReply("Demo state. Speech did not start on this machine.");
      }
    });
  }

  window.addEventListener("resize", measure);
  window.addEventListener("orientationchange", measure);
  if (window.visualViewport) {
    window.visualViewport.addEventListener("resize", measure);
  }

  measure();
  if (root.getAttribute("data-form") !== "glance") promptEl.focus();
})();
