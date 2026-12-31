// Hanya menjawab pertanyaan Stowy di komputer ini. Tidak membaca isi halaman, riwayat, atau cookie.
const HOST = "dev.stowy.chrome";
const PROTOCOL = 1;
const RETRIES = 3;

let port;
let failures = 0;

const isWeb = (url) => /^https?:\/\//i.test(url ?? "");
const addressOf = (tab) => tab.pendingUrl || tab.url;

async function profileId() {
  const { profile } = await chrome.storage.local.get("profile");
  if (profile) return profile;
  const created = crypto.randomUUID();
  await chrome.storage.local.set({ profile: created });
  return created;
}

async function normalWindows() {
  const all = await chrome.windows.getAll({ populate: true, windowTypes: ["normal"] });
  return all.filter((w) => !w.incognito);
}

const answers = {
  hello: async () => ({ protocol: PROTOCOL, profile: await profileId() }),

  tabs: async () => ({
    tabs: (await normalWindows()).flatMap((w) =>
      w.tabs
        .filter((t) => isWeb(addressOf(t)))
        .map((t) => ({ url: addressOf(t), title: (t.title ?? "").slice(0, 300), window: w.id })),
    ),
  }),

  // Tab yang sudah terbuka dipakai lagi di tempatnya. Tidak ada tab yang dipindah atau ditutup.
  open: async ({ windows }) => {
    const existing = (await normalWindows()).flatMap((w) => w.tabs);
    const results = [];
    let first;
    let created = false;
    for (const tabs of windows) {
      const fresh = [];
      for (const { item, url } of tabs) {
        const found = existing.find((t) => addressOf(t) === url);
        first ??= found;
        if (found) results.push({ item, outcome: "alreadyOpen" });
        else if (isWeb(url)) fresh.push({ item, url });
        else results.push({ item, outcome: "failed" });
      }
      if (!fresh.length) continue;
      const outcome = await chrome.windows.create({ url: fresh.map((t) => t.url), focused: true }).then(
        () => "opened",
        () => "failed",
      );
      created ||= outcome === "opened";
      results.push(...fresh.map(({ item }) => ({ item, outcome })));
    }
    if (first && !created) {
      await chrome.tabs.update(first.id, { active: true });
      await chrome.windows.update(first.windowId, { focused: true });
    }
    return { results };
  },
};

async function answer(from, message) {
  failures = 0;
  void chrome.action.setTitle({ title: "Stowy: connected" });
  let reply;
  try {
    reply = await answers[message.type](message);
  } catch (error) {
    reply = { error: String(error) };
  }
  // Stowy menunggu tepat satu jawaban untuk tiap pertanyaan.
  from.postMessage({ id: message.id, ...reply });
}

function connect() {
  if (port) return;
  const opened = chrome.runtime.connectNative(HOST);
  port = opened;
  opened.onMessage.addListener((message) => void answer(opened, message));
  opened.onDisconnect.addListener(() => {
    void chrome.runtime.lastError;
    port = undefined;
    void chrome.action.setTitle({ title: "Stowy: not connected. Click to connect." });
    // Setelah itu, berpindah tab atau klik ikon akan mencoba lagi.
    if (++failures <= RETRIES) setTimeout(connect, 3000);
  });
}

chrome.runtime.onInstalled.addListener(connect);
chrome.runtime.onStartup.addListener(connect);
chrome.tabs.onActivated.addListener(connect);
chrome.action.onClicked.addListener(connect);
connect();
