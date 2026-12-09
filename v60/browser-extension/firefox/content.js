// Replaces emoji pictures (<img alt="😀">, <span class="emoji" style="background-image:…">) with the
// style chosen in EmojiKey. Swaps happen before the page is painted, so the site's own emoji never show.
(() => {
  const api = typeof browser !== "undefined" ? browser : chrome;
  console.log("[EmojiKey] extension loaded on " + location.hostname);
  const EMOJI = /\p{Extended_Pictographic}|\p{Regional_Indicator}|⃣/u;
  const BG_SEL = '.emoji[style*="/emoji/"], [data-plain-text]:not(img)';
  const OLD = 'img.emoji, img[data-plain-text]';

  // Until an emoji has its new picture, hide the site's picture (no flash of the old style).
  // If EmojiKey does not answer, data-ek-fail brings the site's picture back.
  // While a picture is still being found the emoji stays invisible (never the black text glyph).
  const css = document.createElement("style");
  // An emoji whose picture is not ready within LATE_MS is shown with the site's own picture (data-ek-late)
  // and swapped as soon as the right one arrives: a short wait is invisible, a long gap never happens.
  const LATE_MS = 120;
  // Inside the message box (contenteditable) nothing is ever hidden: a gap there is worse than the old picture.
  const pend = ":not([data-ek-ok]):not([data-ek-fail]):not([data-ek-late]):not([contenteditable] *)";
  css.textContent =
    `${BG_SEL.split(",").map((s) => s.trim() + pend).join(",")}{background-image:none!important}` +
    `img.emoji${pend},img[data-plain-text]${pend}{visibility:hidden!important}`;
  (document.head || document.documentElement).appendChild(css);

  const seen = new Set();
  const counts = {};
  function report(msg, kind) {
    kind = kind || "info";
    counts[kind] = (counts[kind] || 0) + 1;
    if (counts[kind] <= (kind === "html" ? 3 : 25) && !seen.has(msg)) {
      seen.add(msg);
      console.log("[EmojiKey] " + msg);
    }
  }

  const decoded = new Map(); // picture -> Image object kept so the browser has it decoded and cached
  function predecode(src) {
    if (!src || decoded.has(src)) return;
    const im = new Image();
    im.src = src;
    if (im.decode) im.decode().catch(() => {});
    decoded.set(src, im);
    if (decoded.size > 400) decoded.delete(decoded.keys().next().value);
  }

  const drawn = new Map();
  function windowsPicture(emoji) {
    if (drawn.has(emoji)) return drawn.get(emoji);
    let out = null;
    try {
      const c = document.createElement("canvas");
      c.width = c.height = 64;
      const g = c.getContext("2d");
      g.font = '50px "Segoe UI Emoji", "Segoe UI Symbol", sans-serif';
      g.textAlign = "center";
      g.textBaseline = "middle";
      g.fillText(emoji, 32, 35);
      out = c.toDataURL("image/png");
    } catch (e) {}
    drawn.set(emoji, out);
    return out;
  }

  // emoji -> picture (data URL) once known; null = EmojiKey has none (or is not running).
  // EmojiKey hands over ALL pictures of the chosen style once; they are kept in this site's IndexedDB
  // and loaded when the page starts, so no emoji ever waits for a request.
  const resolved = new Map();
  const pending = new Map();
  let failures = 0;
  let style = "";
  try {
    style = localStorage.getItem("emojikey-style") || "";
    document.documentElement.classList.toggle("ek-sys", style.startsWith("S"));
  } catch (e) {}

  // Hot cache: the emoji this site used most recently, kept in localStorage, which is read SYNCHRONOUSLY,
  // so they are swapped in the very first pass, before anything is painted (no waiting, no flash).
  const HOT_KEY = "emojikey-hot", HOT_MAX = 250, PNG = "data:image/png;base64,";
  const used = new Map(); // emoji -> base64 (without the data: prefix)
  try {
    const hot = JSON.parse(localStorage.getItem(HOT_KEY) || "null");
    if (hot && hot.style === style && hot.map) {
      for (const [k, v] of Object.entries(hot.map)) {
        used.set(k, v);
        resolved.set(k, PNG + v);
        if (k.includes("\uFE0F")) resolved.set(k.replace(/\uFE0F/g, ""), PNG + v);
      }
    }
  } catch (e) {}
  // On a site that has shown emoji, EVERY picture is kept in memory (read from IndexedDB right at page start),
  // so an emoji typed later is found at once, in the same instant it is inserted - no waiting, no gap.
  let warmed = false;
  function keep(k, v) {
    if (!v) return;
    resolved.set(k, v);
    if (k.includes("\uFE0F")) resolved.set(k.replace(/\uFE0F/g, ""), v);
  }
  function warmAll() {
    if (warmed) return;
    warmed = true;
    dbLoadAll().then(({ keys, vals }) => {
      keys.forEach((k, i) => keep(k, vals[i]));
      scan(document.documentElement);
    });
  }
  let siteMarked = false;
  let siteFlag = false; // this site has shown emoji before
  try {
    siteFlag = !!localStorage.getItem("emojikey-site");
    if (siteFlag) setTimeout(warmAll, 0);
  } catch (e) {}

  setTimeout(() => {
    let i = 0;
    for (const v of used.values()) setTimeout(() => predecode(PNG + v), 4 * i++);
  }, 0);

  let hotTimer = 0;
  function noteUse(emoji, src) {
    if (src && !siteMarked) {
      siteMarked = true;
      siteFlag = true;
      loadBulk(false);
      try {
        localStorage.setItem("emojikey-site", "1");
      } catch (e) {}
      warmAll();
    }
    if (!src || !src.startsWith(PNG) || used.has(emoji)) return;
    used.set(emoji, src.slice(PNG.length));
    if (hotTimer) return;
    hotTimer = setTimeout(() => {
      hotTimer = 0;
      try {
        while (used.size > HOT_MAX) used.delete(used.keys().next().value);
        localStorage.setItem(HOT_KEY, JSON.stringify({ style, map: Object.fromEntries(used) }));
      } catch (e) {}
    }, 1000);
  }

  let dbp = null;
  function db() {
    if (!dbp) {
      dbp = new Promise((resolve) => {
        try {
          const rq = indexedDB.open("emojikey", 1);
          rq.onupgradeneeded = () => rq.result.createObjectStore("pics");
          rq.onsuccess = () => resolve(rq.result);
          rq.onerror = () => resolve(null);
        } catch (e) {
          resolve(null);
        }
      });
    }
    return dbp;
  }
  async function dbPutMany(entries) {
    const d = await db();
    if (!d) return;
    // small transactions one after another: lookups can slip in between instead of waiting for all 3700 writes
    for (let i = 0; i < entries.length; i += 150) {
      await new Promise((resolve) => {
        try {
          const tx = d.transaction("pics", "readwrite");
          const st = tx.objectStore("pics");
          for (const [k, v] of entries.slice(i, i + 150)) st.put(v, k);
          tx.oncomplete = tx.onerror = tx.onabort = () => resolve();
        } catch (e) {
          resolve();
        }
      });
    }
  }
  async function dbClear() {
    const d = await db();
    if (!d) return;
    try {
      d.transaction("pics", "readwrite").objectStore("pics").clear();
    } catch (e) {}
  }
  async function dbGet(k) {
    const d = await db();
    if (!d) return null;
    return new Promise((resolve) => {
      try {
        const rq = d.transaction("pics", "readonly").objectStore("pics").get(k);
        rq.onsuccess = () => resolve(rq.result || null);
        rq.onerror = () => resolve(null);
      } catch (e) {
        resolve(null);
      }
    });
  }
  async function dbGetAny(emoji) {
    const d = await db();
    if (!d) return null;
    const bare = emoji.replace(/\uFE0F/g, "");
    const keys = [...new Set([emoji, bare, bare + "\uFE0F"])];
    return new Promise((resolve) => {
      try {
        const st = d.transaction("pics", "readonly").objectStore("pics");
        const res = [];
        let left = keys.length;
        const done = () => --left === 0 && resolve(res.find(Boolean) || null);
        keys.forEach((k, i) => {
          const rq = st.get(k);
          rq.onsuccess = () => {
            res[i] = rq.result;
            done();
          };
          rq.onerror = done;
        });
      } catch (e) {
        resolve(null);
      }
    });
  }
  async function dbCount() {
    const d = await db();
    if (!d) return 0;
    return new Promise((resolve) => {
      try {
        const rq = d.transaction("pics", "readonly").objectStore("pics").count();
        rq.onsuccess = () => resolve(rq.result || 0);
        rq.onerror = () => resolve(0);
      } catch (e) {
        resolve(0);
      }
    });
  }
  async function dbLoadAll() {
    const d = await db();
    if (!d) return { keys: [], vals: [] };
    return new Promise((resolve) => {
      try {
        const st = d.transaction("pics", "readonly").objectStore("pics");
        const keys = st.getAllKeys();
        const vals = st.getAll();
        vals.onsuccess = () => resolve({ keys: keys.result || [], vals: vals.result || [] });
        vals.onerror = () => resolve({ keys: [], vals: [] });
      } catch (e) {
        resolve({ keys: [], vals: [] });
      }
    });
  }

  function setStyle(v) {
    style = v;
    try {
      localStorage.setItem("emojikey-style", v);
    } catch (e) {}
    document.documentElement.classList.toggle("ek-sys", v.startsWith("S"));
  }
  // EmojiKey's style changed (iPhone <-> Android <-> Windows): forget old pictures and redo the page
  function noteStyle(v) {
    if (!v) return;
    if (style && style !== v) {
      resolved.clear();
      used.clear();
      try {
        localStorage.removeItem(HOT_KEY);
      } catch (e) {}
      dbClear();
      document.querySelectorAll("[data-ek-ok]").forEach((e) => delete e.dataset.ekOk);
      setStyle(v);
      if (siteFlag) loadBulk(true);
      scan(document.documentElement);
    }
    setStyle(v);
  }

  // EmojiKey hands over the pictures in small parts (300 at a time, the most used first). Each part is usable the
  // moment it arrives and is stored in this site's IndexedDB (browser storage, nothing to place anywhere).
  // Only sites that show emoji ask for them.
  let bulkRunning = false;
  const askPart = (from) =>
    new Promise((resolve) => {
      try {
        api.runtime.sendMessage({ part: true, from, n: 300, size: 48 }, (r) => {
          void (api.runtime && api.runtime.lastError);
          resolve(r || null);
        });
      } catch (e) {
        resolve(null);
      }
    });
  async function loadBulk(force) {
    if (bulkRunning) return;
    bulkRunning = true;
    try {
      const meta = Number(localStorage.getItem("emojikey-bulk-at") || 0);
      if (!force && (await dbCount()) > 800 && Date.now() - meta < 6 * 3600 * 1000) return;
      let from = 0,
        total = Infinity;
      while (from < total) {
        const r = await askPart(from);
        if (!r || !r.map) return;
        if (r.style && style && r.style !== style) return noteStyle(r.style); // style changed meanwhile: start over
        if (r.total) total = r.total;
        const entries = Object.entries(r.map);
        entries.forEach(([k, v]) => keep(k, v)); // usable at once
        scan(document.documentElement);
        await dbPutMany(entries);
        from += 300;
      }
      try {
        localStorage.setItem("emojikey-bulk-at", String(Date.now()));
      } catch (e) {}
    } catch (e) {
    } finally {
      bulkRunning = false;
    }
  }

  // First pass uses the hot cache (instant); everything else is looked up in IndexedDB or asked from EmojiKey
  scan(document.documentElement);
  api.runtime.sendMessage({ emoji: "\u{1F642}" }, (r) => {
    void (api.runtime && api.runtime.lastError);
    if (r && r.style) noteStyle(r.style);
    if (siteFlag) loadBulk(false);
  });

  // Typing: look at the message box right away (and again a moment later) instead of waiting for a timer
  function scanBox(t) {
    const box = t && t.closest && t.closest("[contenteditable]");
    if (!box) return;
    scan(box);
    requestAnimationFrame(() => scan(box));
    setTimeout(() => scan(box), 60);
    setTimeout(() => scan(box), 250);
  }
  for (const ev of ["input", "keyup", "paste"]) document.addEventListener(ev, (e) => scanBox(e.target), true);

  // Sites write the same emoji with or without the invisible variation selector (U+FE0F)
  function known(emoji) {
    if (resolved.get(emoji)) return emoji;
    const bare = emoji.replace(/\uFE0F/g, "");
    if (resolved.get(bare)) return bare;
    if ([...bare].length === 1 && resolved.get(bare + "\uFE0F")) return bare + "\uFE0F";
    return null;
  }

  function whenReady(emoji, cb) {
    const k = known(emoji);
    if (k) return cb(resolved.get(k), "memory"); // instant
    if (resolved.has(emoji) && resolved.get(emoji) === null) return cb(null, "none");
    let p = pending.get(emoji);
    if (!p) {
      // The stored picture and EmojiKey are asked AT THE SAME TIME; whichever has a picture first wins.
      const fromDb = dbGetAny(emoji).then((v) => (v ? { url: v, how: "db" } : null));
      const fromApp = new Promise((resolve) => {
        try {
          api.runtime.sendMessage({ emoji }, (r) => {
            void (api.runtime && api.runtime.lastError);
            resolve(r && r.url ? { ...r, how: "app" } : r || null);
          });
        } catch (e) {
          resolve(null);
        }
      });
      p = new Promise((resolve) => {
        let left = 2,
          app = null;
        fromDb.then((r) => (r ? resolve(r) : --left === 0 && resolve(app)));
        fromApp.then((r) => {
          app = r;
          if (r && r.url) resolve(r);
          else if (--left === 0) resolve(app);
        });
      }).then((r) => {
        pending.delete(emoji);
        if (r && r.style) noteStyle(r.style);
        const src = r && r.url === "text" ? windowsPicture(emoji) : r && r.url;
        if (src || ++failures > 3) resolved.set(emoji, src || null); // a few early failures are retried
        if (src && r.how === "app") dbPutMany([[emoji, src]]);
        return { src: src || null, how: (r && r.how) || "none" };
      });
      pending.set(emoji, p);
    }
    p.then((x) => cb(x.src, x.how));
  }

  // The emoji an element shows: alt / data attributes, its text, or the code point in its file name
  function emojiOf(el) {
    for (const a of ["alt", "data-plain-text", "aria-label", "title", "data-emoji", "data-text"]) {
      const v = el.getAttribute(a);
      if (v && EMOJI.test(v)) return v;
    }
    if (el.tagName !== "IMG") {
      const t = (el.textContent || "").trim();
      if (t && t.length <= 24 && EMOJI.test(t)) return t;
    }
    const m = /\/([0-9a-f]{4,6}(?:[-_][0-9a-f]{4,6})*)\.(?:png|svg|webp|gif)/i.exec(el.getAttribute("src") || "");
    if (m) {
      try {
        const s = String.fromCodePoint(...m[1].split(/[-_]/).map((h) => parseInt(h, 16)));
        if (EMOJI.test(s)) return s;
      } catch (e) {}
    }
    return null;
  }

  function swap(el) {
    const emoji = emojiOf(el);
    const isImg = el.tagName === "IMG";
    if (!emoji) {
      if (isImg && el.closest && el.closest("[contenteditable]")) report("unknown image in the message box: " + el.outerHTML.slice(0, 400));
      return;
    }
    if (emoji.length > 24 || /[A-Za-z]{2}/.test(emoji)) return;
    if (!isImg && !el.matches(BG_SEL)) return;
    // v1.7: sites (WhatsApp Web's chat list, for one) REUSE the same element for another emoji and only change
    // alt / data-plain-text, leaving src alone. Remember which emoji our picture belongs to; if it is no longer the
    // one the element shows, forget the old picture and look the new emoji up (never keep a picture of another emoji).
    if (el.dataset.ekEmoji && el.dataset.ekEmoji !== emoji) {
      delete el.dataset.ekOk;
      delete el.dataset.ekDone;
      delete el.dataset.ekWait;
      delete el.dataset.ekLate;
      delete el.dataset.ekFail;
      delete el.dataset.ekEmoji;
    }
    if (isImg && el.dataset.ekOk && el.dataset.ekDone === el.src) return;
    if (!isImg && el.dataset.ekOk && el.style.backgroundImage.startsWith('url("data:image/png')) return;
    if (!el.dataset.ekOk && !el.dataset.ekWait) {
      el.dataset.ekWait = "1";
      setTimeout(() => {
        if (!el.dataset.ekOk) el.dataset.ekLate = "1";
      }, LATE_MS);
    }
    const t0 = performance.now();
    whenReady(emoji, (src, how) => {
      if (emojiOf(el) !== emoji) return; // the element shows another emoji by now: that one has its own swap
      if (!src) {
        el.dataset.ekFail = "1";
        return report("no picture for " + emoji + " (EmojiKey not running, or no iPhone/Android/Windows chosen)");
      }
      delete el.dataset.ekFail;
      predecode(src);
      noteUse(emoji, src);
      if (isImg) {
        el.removeAttribute("srcset");
        el.style.setProperty("background-image", "none", "important");
        el.style.setProperty("object-fit", "contain", "important");
        el.src = src;
        el.dataset.ekDone = el.src;
      } else {
        el.style.setProperty("background-image", `url("${src}")`, "important");
        el.style.setProperty("background-size", "contain", "important");
        el.style.setProperty("background-position", "center", "important");
        el.style.setProperty("background-repeat", "no-repeat", "important");
      }
      el.dataset.ekOk = "1";
      el.dataset.ekEmoji = emoji;
      report("replacing emoji pictures");
      report(`${emoji} from ${how} in ${Math.round(performance.now() - t0)} ms`, "time");
    });
  }

  function scan(root) {
    if (root.nodeType !== 1) return;
    if (root.tagName === "IMG") swap(root);
    root.querySelectorAll && root.querySelectorAll("img, .emoji, [data-plain-text], [style*=\"/emoji/\"]").forEach(swap);
  }

  // Runs before the browser paints the change, so nothing old is ever visible
  // What does the site put in the message box when an emoji is typed, and when is it ready? (see the console)
  function inBox(n) {
    const el = n.nodeType === 1 ? n : n.parentElement;
    return !!(el && el.closest && el.closest("[contenteditable]"));
  }
  function trace(n) {
    if (n.nodeType === 3) {
      if (EMOJI.test(n.data) && inBox(n)) report("message box got an emoji as TEXT: " + n.data.slice(0, 12) + " (page draws it with the system font)", "composer");
      return;
    }
    if (n.nodeType !== 1 || !n.querySelectorAll) return;
    const imgs = n.tagName === "IMG" ? [n] : [...n.querySelectorAll("img")];
    for (const el of imgs) {
      if (!inBox(el)) continue;
      const e = emojiOf(el);
      if (!e) continue;
      for (const ms of [30, 400, 2000]) {
        setTimeout(() => {
          report(`message box ${e} after ${ms} ms: replaced=${!!el.dataset.ekOk} loaded=${el.complete && el.naturalWidth > 0} visibility=${getComputedStyle(el).visibility} inPage=${el.isConnected}`, "composer");
        }, ms);
      }
    }
  }

  new MutationObserver((list) => {
    for (const m of list) {
      if (m.type === "attributes") swap(m.target);
      else if (m.type === "characterData") trace(m.target);
      else
        m.addedNodes.forEach((n) => {
          scan(n);
          trace(n);
        });
    }
  }).observe(document.documentElement, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ["src", "alt", "data-plain-text", "aria-label", "style"] });

  scan(document.documentElement);
  setInterval(() => scan(document.documentElement), 1500);
})();
