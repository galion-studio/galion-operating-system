/* SPDX-License-Identifier: MIT */
/* Copyright (c) 2026 Galion Labs
   Offline founder vision archive. Loads local manifest.json, then the example. */

(function () {
  "use strict";

  var statusEl = document.getElementById("status");
  var bannerEl = document.getElementById("banner");
  var titleEl = document.getElementById("entry-title");
  var metaEl = document.getElementById("entry-meta");
  var audioEl = document.getElementById("audio");
  var audioNoteEl = document.getElementById("audio-note");
  var searchEl = document.getElementById("search");
  var searchCountEl = document.getElementById("search-count");
  var segmentsEl = document.getElementById("segments");
  var entriesEl = document.getElementById("entries");
  var factManifest = document.getElementById("fact-manifest");
  var factSpeaker = document.getElementById("fact-speaker");
  var factRecorded = document.getElementById("fact-recorded");
  var factDuration = document.getElementById("fact-duration");
  var factAudio = document.getElementById("fact-audio");
  var factTranscript = document.getElementById("fact-transcript");
  var factTimestamps = document.getElementById("fact-timestamps");

  var archive = null;
  var sourceLabel = "";
  var currentIndex = 0;
  var audioReady = false;

  function setStatus(text) {
    statusEl.textContent = text;
  }

  function showBanner(text) {
    bannerEl.hidden = !text;
    bannerEl.textContent = text || "";
  }

  function formatTime(seconds) {
    var total = Math.max(0, Number(seconds) || 0);
    var m = Math.floor(total / 60);
    var s = total - m * 60;
    var whole = Math.floor(s);
    var frac = Math.round((s - whole) * 10);
    if (frac === 10) {
      whole += 1;
      frac = 0;
    }
    if (whole === 60) {
      m += 1;
      whole = 0;
    }
    return m + ":" + String(whole).padStart(2, "0") + "." + frac;
  }

  function formatDuration(seconds) {
    if (seconds == null || seconds === "") return "not recorded";
    return Number(seconds).toFixed(1) + " s";
  }

  function loadJson(url) {
    return fetch(url, { cache: "no-store" }).then(function (res) {
      if (!res.ok) throw new Error("missing");
      return res.json();
    });
  }

  function loadArchive() {
    return loadJson("manifest.json")
      .then(function (data) {
        sourceLabel = "manifest.json";
        return data;
      })
      .catch(function () {
        return loadJson("manifest.example.json").then(function (data) {
          sourceLabel = "manifest.example.json";
          return data;
        });
      });
  }

  function currentEntry() {
    if (!archive || !archive.entries || !archive.entries.length) return null;
    return archive.entries[currentIndex] || archive.entries[0];
  }

  function isExample(data) {
    return !!(data && (data.example || sourceLabel === "manifest.example.json"));
  }

  function escapeHtml(text) {
    return String(text)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function highlight(text, query) {
    var safe = escapeHtml(text);
    if (!query) return safe;
    var needle = query.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    return safe.replace(new RegExp(needle, "ig"), function (match) {
      return "<mark>" + match + "</mark>";
    });
  }

  function tryAudio(entry) {
    audioReady = false;
    audioEl.removeAttribute("src");
    audioEl.hidden = true;
    audioEl.load();

    var paths = entry && entry.audio ? entry.audio.slice() : [];
    if (!paths.length) {
      audioNoteEl.textContent = "No local audio path is listed for this recording.";
      factAudio.textContent = "none listed";
      return;
    }

    var i = 0;
    function next() {
      if (i >= paths.length) {
        audioNoteEl.textContent =
          "The recording is not beside this page. Keep the .m4a or .wav on this machine and copy it into audio/. It is not in git.";
        factAudio.textContent = "local file not found";
        return;
      }
      var path = paths[i++];
      var probe = new Audio();
      probe.preload = "metadata";
      probe.addEventListener("loadedmetadata", function onReady() {
        probe.removeEventListener("error", onFail);
        audioEl.src = path;
        audioEl.hidden = false;
        audioReady = true;
        audioNoteEl.textContent = "Playing the local file " + path + ".";
        factAudio.textContent = path;
      });
      function onFail() {
        probe.removeEventListener("loadedmetadata", onReady);
        next();
      }
      probe.addEventListener("error", onFail);
      probe.src = path;
    }
    next();
  }

  function renderEntries() {
    entriesEl.innerHTML = "";
    if (!archive.entries || archive.entries.length < 2) {
      entriesEl.hidden = true;
      return;
    }
    entriesEl.hidden = false;
    archive.entries.forEach(function (entry, index) {
      var button = document.createElement("button");
      button.type = "button";
      button.textContent = entry.title || entry.id || "Recording " + (index + 1);
      button.setAttribute("aria-current", index === currentIndex ? "true" : "false");
      button.addEventListener("click", function () {
        currentIndex = index;
        render();
      });
      entriesEl.appendChild(button);
    });
  }

  function renderSegments() {
    var entry = currentEntry();
    var query = (searchEl.value || "").trim();
    var segments = (entry && entry.segments) || [];
    var matches = 0;
    segmentsEl.innerHTML = "";

    if (!segments.length && entry && entry.transcript) {
      segments = [{ start: 0, end: entry.duration_s || 0, text: entry.transcript }];
    }

    segments.forEach(function (segment, index) {
      var text = segment.text || "";
      var hit = !query || text.toLowerCase().indexOf(query.toLowerCase()) !== -1;
      if (query && hit) matches += 1;
      if (query && !hit) return;

      var item = document.createElement("li");
      item.dataset.index = String(index);
      var button = document.createElement("button");
      button.type = "button";
      var time = document.createElement("span");
      time.className = "time";
      time.textContent = formatTime(segment.start) + " – " + formatTime(segment.end);
      var said = document.createElement("p");
      said.className = "said";
      said.innerHTML = highlight(text, query);
      button.appendChild(time);
      button.appendChild(said);
      button.addEventListener("click", function () {
        if (!audioReady) return;
        audioEl.currentTime = Number(segment.start) || 0;
        audioEl.play();
      });
      item.appendChild(button);
      if (hit && query) item.classList.add("is-match");
      segmentsEl.appendChild(item);
    });

    if (!segmentsEl.children.length) {
      var empty = document.createElement("li");
      empty.textContent = query ? "No spoken line matches that search." : "No transcript is stored for this recording.";
      segmentsEl.appendChild(empty);
    }

    if (!query) {
      searchCountEl.textContent = segments.length
        ? segments.length + (segments.length === 1 ? " timestamped span." : " timestamped spans.")
        : "";
    } else {
      searchCountEl.textContent = matches + (matches === 1 ? " match." : " matches.");
    }
  }

  function syncActive() {
    var t = audioEl.currentTime || 0;
    var items = segmentsEl.querySelectorAll("li[data-index]");
    var entry = currentEntry();
    var segments = (entry && entry.segments) || [];
    items.forEach(function (item) {
      var segment = segments[Number(item.dataset.index)];
      var active = segment && t >= Number(segment.start) && t < Number(segment.end);
      item.classList.toggle("is-active", !!active);
    });
  }

  function renderFacts(entry) {
    factManifest.textContent = sourceLabel + (isExample(archive) ? " (example / reference data)" : "");
    factSpeaker.textContent = (entry && entry.speaker) || "—";
    factRecorded.textContent =
      (entry && (entry.recorded_label || entry.recorded_at || entry.transcribed_at)) || "—";
    factDuration.textContent = formatDuration(entry && entry.duration_s);
    factTranscript.textContent = (entry && entry.transcript_source) || "Stored with the manifest entry.";
    factTimestamps.textContent = (entry && entry.segment_note) || "Segment times come from the local manifest.";
  }

  function render() {
    var entry = currentEntry();
    renderEntries();
    if (!entry) {
      titleEl.textContent = "No recording";
      metaEl.textContent = "";
      setStatus("The archive has no entries.");
      return;
    }
    titleEl.textContent = entry.title || entry.id;
    metaEl.textContent = [entry.speaker, entry.recorded_label || entry.recorded_at || entry.transcribed_at, formatDuration(entry.duration_s)]
      .filter(Boolean)
      .join(" · ");
    renderFacts(entry);
    tryAudio(entry);
    renderSegments();
  }

  audioEl.addEventListener("timeupdate", syncActive);
  audioEl.addEventListener("seeked", syncActive);
  searchEl.addEventListener("input", renderSegments);

  loadArchive()
    .then(function (data) {
      archive = data;
      currentIndex = 0;
      if (isExample(data)) {
        showBanner(
          "Example / reference data. This page is showing manifest.example.json, including the 26 December 2026 verbatim founder vision transcript. Copy it to manifest.json after a local transcription. Private audio is not in git."
        );
        setStatus("Example archive. Local manifest.json was not found.");
      } else {
        showBanner("");
        setStatus("Local archive from manifest.json.");
      }
      render();
    })
    .catch(function () {
      setStatus("The archive could not load a manifest.");
      showBanner(
        "Serve this folder on loopback so the page can read manifest.json or manifest.example.json. Example: python3 -m http.server 8765 --bind 127.0.0.1"
      );
    });
})();
