// Fetches emoji pictures from the EmojiKey app running on this computer (127.0.0.1 only).
const api = typeof browser !== "undefined" ? browser : chrome;
const PORT = 47831;

function toDataUrl(blob) {
  return new Promise((resolve) => {
    const r = new FileReader();
    r.onloadend = () => resolve(r.result);
    r.onerror = () => resolve(null);
    r.readAsDataURL(blob);
  });
}

async function picture(emoji) {
  const hex = Array.from(emoji).map((c) => c.codePointAt(0).toString(16)).join("-");
  try {
    const res = await fetch(`http://127.0.0.1:${PORT}/e?c=${hex}&s=64`);
    const style = res.headers.get("X-EmojiKey-Style") || "";
    if (res.status === 204) return { url: "text", style }; // EmojiKey is set to "Windows": draw real text
    if (!res.ok) return null;
    return { url: await toDataUrl(await res.blob()), style };
  } catch (e) {
    return null; // EmojiKey is not running or has no iPhone/Android style selected
  }
}

// Every emoji picture of the chosen style in one go (kept by the page, so nothing waits later)
async function everything(size) {
  try {
    const res = await fetch(`http://127.0.0.1:${PORT}/all?s=${size}`);
    const style = res.headers.get("X-EmojiKey-Style") || "";
    if (res.status !== 200) return { style, map: null };
    return { style, map: await res.json() };
  } catch (e) {
    return null;
  }
}

// A part of the set (pictures from..from+n of the list, most used first)
async function part(from, n, size) {
  try {
    const res = await fetch(`http://127.0.0.1:${PORT}/part?s=${size}&from=${from}&n=${n}`);
    const style = res.headers.get("X-EmojiKey-Style") || "";
    if (res.status !== 200) return { style, map: null };
    return { style, total: Number(res.headers.get("X-EmojiKey-Total") || 0), map: await res.json() };
  } catch (e) {
    return null;
  }
}

api.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  if (msg && msg.part) {
    part(msg.from || 0, msg.n || 300, msg.size || 48).then((r) => sendResponse(r || { map: null }));
    return true;
  }
  if (msg && msg.all) {
    everything(msg.size || 48).then((r) => sendResponse(r || { map: null }));
    return true;
  }
  if (!msg || typeof msg.emoji !== "string") return false;
  picture(msg.emoji).then((r) => sendResponse(r || { url: null }));
  return true; // answer asynchronously
});
