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

/** Browser terus menjalankan kode lama setelah Stowy diperbarui. Sekali per versi, supaya tidak berputar terus. */
async function outdated(version) {
  if (!version || version === chrome.runtime.getManifest().version) return false;
  const { reloadedFor } = await chrome.storage.local.get("reloadedFor");
  if (reloadedFor === version) return false;
  await chrome.storage.local.set({ reloadedFor: version });
  return true;
}

async function normalWindows() {
  const all = await chrome.windows.getAll({ populate: true, windowTypes: ["normal"] });
  return all.filter((w) => !w.incognito);
}

const isBlank = (url) => /^(about:blank|[a-z-]+:\/\/(newtab|new-tab-page)\/?)$/i.test(url ?? "");
/** Hanya merapikan tampilan. Kegagalannya tidak boleh menghapus hasil tab yang sudah terbuka. */
const bringForward = (windowId) => chrome.windows.update(windowId, { focused: true }).catch(() => {});
const outcomeOf = (work) => work.then(() => "opened", () => "failed");

/** Di jendela `near`, atau di jendela yang hanya berisi tab kosong `blank`, atau di jendela baru. */
async function openTabs(urls, near, blank) {
  const host = near ?? blank;
  if (!host) {
    const outcome = await outcomeOf(chrome.windows.create({ url: urls, focused: true }));
    return urls.map(() => outcome);
  }
  const { windowId } = host;
  const outcomes = [];
  for (const [n, url] of urls.entries()) {
    outcomes.push(await outcomeOf(chrome.tabs.create({ windowId, url, active: n === 0 })));
  }
  // Mengganti alamat tab kosong bisa gagal diam-diam selagi dimuat, jadi tabnya ditutup setelah ada penggantinya.
  if (!near && outcomes.includes("opened")) {
    const now = await chrome.tabs.get(blank.id).catch(() => undefined);
    if (isBlank(now && addressOf(now))) await chrome.tabs.remove(blank.id).catch(() => {});
  }
  await bringForward(windowId);
  return outcomes;
}

/** Logo situs dari simpanan browser, jadi tidak ada permintaan ke internet. */
async function iconOf(tab) {
  if (!tab.favIconUrl) return undefined;
  const query = new URLSearchParams({ pageUrl: addressOf(tab), size: "32" });
  try {
    const answer = await fetch(chrome.runtime.getURL(`/_favicon/?${query}`));
    const bytes = new Uint8Array(await answer.arrayBuffer());
    return `data:image/png;base64,${btoa(String.fromCharCode(...bytes))}`;
  } catch {
    return undefined;
  }
}

const answers = {
  hello: async () => ({ protocol: PROTOCOL, profile: await profileId() }),

  tabs: async () => {
    const tabs = (await normalWindows()).flatMap((w) => w.tabs.filter((t) => isWeb(addressOf(t))));
    const read = async (t) => ({ url: addressOf(t), title: (t.title ?? "").slice(0, 300), window: t.windowId, icon: await iconOf(t) });
    return { tabs: await Promise.all(tabs.map(read)) };
  },

  // Tab yang sudah terbuka dipakai lagi di tempatnya. Tidak ada tab yang dipindah, dan hanya tab kosong yang ditutup.
  // `beside` berisi alamat tab lain dari jendela asal yang sama, yang tidak ikut diminta.
  open: async ({ windows, beside = [] }) => {
    const all = await normalWindows();
    const existing = all.flatMap((w) => w.tabs);
    const at = (url) => existing.find((t) => addressOf(t) === url);
    let blank = all.find((w) => w.tabs.length === 1 && isBlank(addressOf(w.tabs[0])))?.tabs[0];
    const results = [];
    let first;
    let created = false;
    for (const [i, tabs] of windows.entries()) {
      const fresh = [];
      for (const { item, url } of tabs) {
        const found = at(url);
        first ??= found;
        if (found) results.push({ item, outcome: "alreadyOpen" });
        else if (isWeb(url)) fresh.push({ item, url });
        else results.push({ item, outcome: "failed" });
      }
      if (!fresh.length) continue;
      const near = [...tabs.map((t) => t.url), ...(beside[i] ?? [])].map(at).find(Boolean);
      const outcomes = await openTabs(fresh.map((t) => t.url), near, blank);
      if (!near) blank = undefined;
      created ||= outcomes.includes("opened");
      results.push(...fresh.map(({ item }, n) => ({ item, outcome: outcomes[n] })));
    }
    if (first && !created) {
      await chrome.tabs.update(first.id, { active: true }).catch(() => {});
      await bringForward(first.windowId);
    }
    return { results };
  },
};

async function answer(from, message) {
  if (message.type === "hello" && (await outdated(message.version))) return chrome.runtime.reload();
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
