// The browser's own UI: bar, which-key panel, palette and find box.
// Plain JavaScript; the host inlines it into the UI view. See PROTOCOL.md.
"use strict";

function displayUrl(url) {
  if (!url || url === "about:blank")
    return "";
  try {
    const u = new URL(url);
    if (u.protocol !== "http:" && u.protocol !== "https:")
      return url;
    const rest = u.pathname === "/" && !u.search && !u.hash ? "" : u.pathname + u.search + u.hash;
    return u.host.replace(/^www\./, "") + rest;
  } catch {
    return url;
  }
}

// Plain http to this machine never leaves it, so it is not flagged.
function isLocal(url) {
  try {
    const host = new URL(url).hostname;
    return host === "localhost" || host.endsWith(".localhost") || host === "[::1]" || /^127(\.\d{1,3}){3}$/.test(host);
  } catch {
    return false;
  }
}

// Bridge to the host. Messages out are JSON; the host calls window.__nb back.
var nb = (() => {
  const post = window.ipc.postMessage.bind(window.ipc);
  const send = (msg) => post(JSON.stringify(msg));
  const waiting = new Map();
  let onState = () => {};
  let nextId = 0;
  window.__nb = {
    state: (s) => onState(s),
    suggestions: (id, items) => {
      waiting.get(id)?.(items);
      waiting.delete(id);
    }
  };
  return {
    onState: (cb) => { onState = cb; },
    ready: () => send({ t: "ready" }),
    height: (px) => send({ t: "height", px }),
    close: () => send({ t: "close" }),
    suggest: (mode, query) => new Promise((resolve) => {
      const id = ++nextId;
      waiting.set(id, resolve);
      send({ t: "suggest", id, mode, query });
    }),
    submit: (payload) => send({ t: "submit", ...payload }),
    find: (query) => send({ t: "find", ...query }),
    selectTab: (id) => send({ t: "selectTab", id }),
    closeTab: (id) => send({ t: "closeTab", id }),
    selectSpace: (n) => send({ t: "selectSpace", n }),
    drag: () => send({ t: "drag" })
  };
})();
var SEP = " › ";
function el(tag, cls, parent, text = "") {
  const node = document.createElement(tag);
  node.className = cls;
  if (text)
    node.textContent = text;
  parent?.append(node);
  return node;
}
function setText(node, text) {
  if (node.textContent !== text)
    node.textContent = text;
  node.hidden = !text;
}
var seen = new Map;
function changed(key, value) {
  const json = JSON.stringify(value);
  if (seen.get(key) === json)
    return false;
  seen.set(key, json);
  return true;
}
var root = document.getElementById("root");
var bar = el("div", "bar", root);
var spacesEl = el("div", "spaces", bar);
var tabsEl = el("div", "tabs", bar);
var noticeEl = el("span", "notice", bar);
var info = el("div", "info", bar);
var insecureEl = el("span", "insecure", info);
var urlEl = el("span", "url", info);
var urlHost = el("span", "url-host", urlEl);
var urlRest = el("span", "url-rest", urlEl);
var flagsEl = el("span", "flags", info);
var findEl = el("div", "find", bar);
el("span", "find-label", findEl, "find");
var findInput = el("input", "find-input", findEl);
var findCount = el("span", "find-count", findEl);
var keysEl = el("span", "keys", bar);
var which = el("div", "which", root);
var whichHead = el("div", "which-head", which);
var whichGrid = el("div", "which-grid", which);
el("div", "which-foot", which, "esc close · backspace up");
var palette = el("div", "palette", root);
var paletteLine = el("div", "palette-line", palette);
el("span", "palette-prompt", paletteLine, ">");
var palInput = el("input", "palette-input", paletteLine);
var palList = el("div", "palette-list", palette);
for (const input of [findInput, palInput]) {
  input.type = "text";
  input.spellcheck = false;
  input.autocomplete = "off";
}
bar.hidden = which.hidden = palette.hidden = findEl.hidden = true;
var state = null;
var lastHeight = -1;
function reportHeight() {
  const h = Math.ceil(root.getBoundingClientRect().height);
  if (h === lastHeight)
    return;
  lastHeight = h;
  nb.height(h);
}
new ResizeObserver(reportHeight).observe(root);
function renderBar(s) {
  if (changed("spaces", s.spaces)) {
    spacesEl.replaceChildren(...s.spaces.map((sp) => {
      const chip = el("span", sp.active ? "space active" : "space");
      chip.textContent = sp.name ? `${sp.n}:${sp.name}` : String(sp.n);
      chip.title = `${sp.tabs} tab${sp.tabs === 1 ? "" : "s"}`;
      chip.dataset.n = String(sp.n);
      chip.style.setProperty("--c", sp.color);
      return chip;
    }));
  }
  if (changed("tabs", [s.tabs, s.activeTab])) {
    tabsEl.replaceChildren(...s.tabs.map((t) => {
      const tab = el("span", "tab");
      tab.classList.toggle("active", t.id === s.activeTab);
      tab.classList.toggle("loading", t.loading);
      tab.dataset.id = String(t.id);
      tab.title = t.title || t.url;
      const marks = (t.pinned ? "▪" : "") + (t.loading ? "…" : "");
      if (marks)
        el("span", "tab-mark", tab, marks);
      el("span", "tab-title", tab, t.title || displayUrl(t.url) || "new tab");
      return tab;
    }));
  }
  tabsEl.querySelector(".tab.active")?.scrollIntoView({ inline: "nearest", block: "nearest" });
  setText(noticeEl, s.notice);
  noticeEl.title = s.notice;
  setText(insecureEl, s.url.startsWith("http://") && !isLocal(s.url) ? "not secure" : "");
  const shown = displayUrl(s.url);
  const cut = /^https?:\/\//i.test(s.url) ? shown.search(/[/?#]/) : 0;
  setText(urlHost, cut < 0 ? shown : shown.slice(0, cut));
  setText(urlRest, cut < 0 ? "" : shown.slice(cut));
  urlEl.hidden = !shown;
  urlEl.title = s.url;
  const flags = [s.bookmarked ? "★" : "", s.incognito ? "incognito" : "", s.zoom !== 100 ? `${s.zoom}%` : ""];
  setText(flagsEl, flags.filter(Boolean).join(" "));
  let keys = "";
  if (s.mode === "leader")
    keys = [s.leaderLabel, ...s.pending].join(SEP) + SEP.trimEnd();
  else if (s.mode === "hint")
    keys = "link labels · esc";
  else if (s.labels)
    keys = `${s.leaderLabel} · keys`;
  setText(keysEl, keys);
  keysEl.classList.toggle("live", s.mode !== "normal");
}
bar.addEventListener("click", (e) => {
  const target = e.target;
  const tab = target.closest("[data-id]");
  const space = target.closest("[data-n]");
  if (tab)
    nb.selectTab(Number(tab.dataset.id));
  else if (space)
    nb.selectSpace(Number(space.dataset.n));
  else if (!target.closest(".find"))
    nb.close();
});
tabsEl.addEventListener("auxclick", (e) => {
  const tab = e.target.closest("[data-id]");
  if (tab && e.button === 1)
    nb.closeTab(Number(tab.dataset.id));
});
var FIND_SETTLE = 250;
var findSeq = -1;
var findSentAt = 0;
var findTimer = 0;
function sendFind(forward, next) {
  nb.find({ text: findInput.value, forward, next });
  findSentAt = performance.now();
  clearTimeout(findTimer);
  findTimer = window.setTimeout(renderFindCount, FIND_SETTLE + 10);
  renderFindCount();
}
function renderFindCount() {
  const f = state?.find;
  let text = "";
  if (f && findInput.value) {
    if (f.matches > 0 && f.index > 0)
      text = `${f.index} of ${f.matches}`;
    else if (f.matches > 0)
      text = f.matches === 1 ? "1 match" : `${f.matches} matches`;
    else if (f.matches === 0 && performance.now() - findSentAt >= FIND_SETTLE)
      text = "no matches";
  }
  findCount.textContent = text;
}
function renderFind(s) {
  const open = s.overlay.kind === "find";
  findEl.hidden = !open;
  info.hidden = open;
  if (s.overlay.kind !== "find") {
    findSeq = -1;
    return;
  }
  if (s.overlay.seq !== findSeq) {
    findSeq = s.overlay.seq;
    findInput.focus();
    findInput.select();
    if (findInput.value)
      sendFind(true, false);
  }
  renderFindCount();
}
findInput.addEventListener("input", () => sendFind(true, false));
findInput.addEventListener("keydown", (e) => {
  if (e.isComposing)
    return;
  if (e.key === "Enter") {
    if (findInput.value)
      sendFind(!e.shiftKey, true);
  } else if (e.key !== "Tab")
    return;
  e.preventDefault();
});
function renderWhich(s) {
  which.hidden = !s.which;
  if (!s.which || !changed("which", [s.which, s.leaderLabel, s.pending]))
    return;
  whichHead.textContent = [s.leaderLabel, ...s.pending].join(SEP);
  whichGrid.replaceChildren(...s.which.map((w) => {
    const item = el("div", w.group ? "which-item group" : "which-item");
    el("kbd", "", item, w.key);
    el("span", "which-label", item, (w.group ? "+" : "") + w.label);
    if (w.sticky)
      el("span", "which-sticky", item, "↻").title = "menu stays open";
    return item;
  }));
}
which.addEventListener("click", () => nb.close());
var PLACEHOLDER = {
  open: "search or enter address",
  tabs: "switch tab",
  commands: "run command",
  bookmarks: "open bookmark",
  history: "search history",
  rename: "space name",
  "clear-space": "type clear and press Enter to sign this space out of every site",
  "clear-history": "type clear and press Enter to forget every visited page"
};
// Modes that are a plain text box, with no list underneath.
var PLAIN = new Set(["rename", "clear-space", "clear-history"]);
var pal = null;
var items = [];
var sel = -1;
var request = 0;
var settled = Promise.resolve();
function markSelection() {
  Array.from(palList.children).forEach((row, i) => {
    row.classList.toggle("selected", i === sel);
    if (i === sel)
      row.scrollIntoView({ block: "nearest" });
  });
}
function showItems(list, mode) {
  items = list;
  sel = mode === "open" || list.length === 0 ? -1 : 0;
  palList.hidden = list.length === 0;
  palList.replaceChildren(...list.map((it, i) => {
    const row = el("div", "palette-row");
    row.dataset.i = String(i);
    el("span", "palette-kind", row, it.kind);
    el("span", "palette-title", row, it.title);
    el("span", "palette-detail", row, it.detail);
    return row;
  }));
  markSelection();
}
function query() {
  if (!pal)
    return;
  const id = ++request;
  const mode = pal.mode;
  if (PLAIN.has(mode))
    return showItems([], mode);
  settled = nb.suggest(mode, palInput.value).then((list) => {
    if (id === request)
      showItems(list, mode);
  }, () => {});
}
function submit(item) {
  if (pal)
    nb.submit({ mode: pal.mode, text: palInput.value, item });
}
function move(delta) {
  if (!pal || items.length === 0)
    return;
  const low = pal.mode === "open" ? -1 : 0;
  const span = items.length - low;
  sel = low + ((sel - low + delta) % span + span) % span;
  markSelection();
}
function renderPalette(s) {
  const o = s.overlay;
  if (o.kind !== "palette") {
    if (pal) {
      pal = null;
      request++;
      showItems([], "rename");
      palInput.value = "";
    }
    palette.hidden = true;
    return;
  }
  palette.hidden = false;
  if (pal && pal.seq === o.seq)
    return;
  pal = { mode: o.mode, seq: o.seq };
  palInput.placeholder = PLACEHOLDER[o.mode];
  palInput.value = o.initial;
  showItems([], o.mode);
  palInput.focus();
  palInput.select();
  query();
}
palInput.addEventListener("input", query);
palInput.addEventListener("keydown", (e) => {
  if (e.isComposing)
    return;
  const ctrl = e.ctrlKey && !e.altKey && !e.metaKey;
  if (e.key === "Enter") {
    const opened = pal;
    settled.then(() => {
      if (pal === opened)
        submit(items[sel] ?? null);
    });
  } else if (e.key === "ArrowDown" || e.key === "Tab" && !e.shiftKey || ctrl && e.key === "n")
    move(1);
  else if (e.key === "ArrowUp" || e.key === "Tab" || ctrl && e.key === "p")
    move(-1);
  else
    return;
  e.preventDefault();
});
palList.addEventListener("click", (e) => {
  const row = e.target.closest("[data-i]");
  const item = row ? items[Number(row.dataset.i)] : undefined;
  if (item)
    submit(item);
});
document.addEventListener("mousedown", (e) => {
  if (e.target instanceof HTMLInputElement)
    return;
  e.preventDefault();
  // An empty part of the bar moves the window, as a title bar would.
  const t = e.target;
  if (e.button === 0 && t instanceof Element && t.closest(".bar") && !t.closest("[data-id], [data-n], .find"))
    nb.drag();
});
document.addEventListener("keydown", (e) => {
  if (e.isComposing || e.key !== "Escape" || !state)
    return;
  if (state.overlay.kind === "none" && !state.which)
    return;
  e.preventDefault();
  nb.close();
});
function render(s) {
  state = s;
  root.style.setProperty("--win-h", `${s.windowHeight}px`);
  root.style.setProperty("--inset", `${s.inset || 0}px`);
  root.style.setProperty("--space", s.color);
  root.classList.toggle("bottom", s.bar === "bottom");
  bar.hidden = s.bar === "hidden";
  renderBar(s);
  renderFind(s);
  renderWhich(s);
  renderPalette(s);
  reportHeight();
}
nb.onState(render);
nb.ready();
