import { expect, it, vi } from "vitest";
import source from "../../extension/background.js?raw";

type Tab = { id: number; windowId: number; url: string; favIconUrl?: string };

/** Browser tiruan: jendela berisi tab, cukup untuk aturan membuka tab. */
function browser(...windows: string[][]) {
  let next = 100;
  const all = windows.map((urls, w) => ({ id: w + 1, incognito: false, tabs: urls.map((url): Tab => ({ id: next++, windowId: w + 1, url })) }));
  const listen = { addListener: () => {} };
  let ask: (message: object) => void = () => {};
  let reply: (answer: unknown) => void = () => {};
  const port = {
    onMessage: { addListener: (f: typeof ask) => (ask = f) },
    onDisconnect: listen,
    postMessage: (answer: unknown) => reply(answer),
  };
  const stored = { profile: "p" };
  const add = (windowId: number, url: string) => {
    if (url.includes("gagal")) throw new Error("ditolak");
    all.find((w) => w.id === windowId)!.tabs.push({ id: next++, windowId, url });
  };
  const chrome = {
    runtime: { connectNative: () => port, onInstalled: listen, onStartup: listen, getURL: (path: string) => `chrome-extension://stowy${path}`, getManifest: () => ({ version: "1" }), reload: vi.fn() },
    storage: { local: { get: async () => ({ ...stored }), set: async (values: object) => void Object.assign(stored, values) } },
    action: { setTitle: async () => {}, onClicked: listen },
    tabs: {
      onActivated: listen,
      create: async ({ windowId, url }: Tab) => add(windowId, url),
      get: async (id: number) => all.flatMap((w) => w.tabs).find((t) => t.id === id),
      remove: async (id: number) => all.forEach((w) => (w.tabs = w.tabs.filter((t) => t.id !== id))),
      // Tab kosong yang masih dimuat membatalkan perpindahan alamat, jadi alamatnya sengaja tidak berubah di sini.
      update: async () => {},
    },
    windows: {
      getAll: async () => structuredClone(all),
      create: async ({ url }: { url: string[] }) => {
        const id = all.length + 1;
        all.push({ id, incognito: false, tabs: [] });
        url.forEach((u) => add(id, u));
      },
      update: vi.fn(async () => {}),
    },
  };
  new Function("chrome", source)(chrome);
  const open = (windows: string[][], beside?: string[][]) =>
    new Promise<{ results: { item: string; outcome: string }[] }>((done) => {
      reply = done as typeof reply;
      ask({ id: 1, type: "open", windows: windows.map((w) => w.map((url) => ({ item: url, url }))), beside });
    });
  const hello = (version?: string) => {
    const answered = vi.fn();
    reply = answered;
    ask({ id: 1, type: "hello", version });
    return new Promise((done) => setTimeout(() => done(answered.mock.calls.length), 20));
  };
  const tabs = () =>
    new Promise<{ tabs: { url: string; window: number; icon?: string }[] }>((done) => {
      reply = done as typeof reply;
      ask({ id: 1, type: "tabs" });
    });
  return { open, hello, tabs, all, layout: () => all.map((w) => w.tabs.map((t) => t.url)), chrome };
}
const [a, b, c, lain] = ["https://a.id/", "https://b.id/", "https://c.id/", "https://lain.id/"];

it("membuka tab satu per satu di jendela yang sama dengan tab lain dari sesinya", async () => {
  const { open, layout, chrome } = browser([lain]);
  await open([[a]], [[b, c]]);
  await open([[b]], [[a, c]]);
  await open([[c]], [[a, b]]);
  expect(layout()).toEqual([[lain], [a, b, c]]);
  expect(chrome.windows.update).toHaveBeenLastCalledWith(2, { focused: true });
});

it("memakai jendela kosong yang muncul saat browser baru dibuka", async () => {
  const { open, layout } = browser(["chrome://newtab/"]);
  await open([[a, b], [c]]);
  expect(layout()).toEqual([[a, b], [c]]);
});

it("mempertahankan tab kosong bila tidak ada yang berhasil dibuka", async () => {
  const { open, layout } = browser(["chrome://newtab/"]);
  await open([["https://gagal.id/"]]);
  expect(layout()).toEqual([["chrome://newtab/"]]);
});

it("tidak mengisi jendela yang sedang dipakai", async () => {
  const { open, layout } = browser([lain, "chrome://newtab/"]);
  await open([[a, b]]);
  expect(layout()).toEqual([[lain, "chrome://newtab/"], [a, b]]);
});

it("menambahkan sisanya ke jendela tab yang masih terbuka", async () => {
  const { open, layout } = browser([a, lain]);
  const { results } = await open([[a, b]]);
  expect(results).toEqual([{ item: a, outcome: "alreadyOpen" }, { item: b, outcome: "opened" }]);
  expect(layout()).toEqual([[a, lain, b]]);
});

it("melaporkan hanya tab yang gagal", async () => {
  const { open } = browser([a]);
  const { results } = await open([["https://gagal.id/", b]], [[a]]);
  expect(results.map((r) => r.outcome)).toEqual(["failed", "opened"]);
});

it("memuat ulang diri sekali saat Stowy membawa versi lain", async () => {
  const { hello, chrome } = browser();
  expect(await hello("1")).toBe(1);
  expect(chrome.runtime.reload).not.toHaveBeenCalled();
  // Tidak menjawab, supaya Stowy menunggu versi barunya.
  expect(await hello("2")).toBe(0);
  expect(chrome.runtime.reload).toHaveBeenCalledTimes(1);
  // Masih versi lama setelah dimuat ulang, jadi tetap tersambung daripada berputar terus.
  expect(await hello("2")).toBe(1);
  expect(chrome.runtime.reload).toHaveBeenCalledTimes(1);
});

it("mengambil logo situs dari simpanan browser, bukan dari internet", async () => {
  const seen: string[] = [];
  vi.stubGlobal("fetch", async (url: string) => {
    seen.push(url);
    if (url.includes("c.id")) throw new Error("gagal");
    return new Response(new Uint8Array([1, 2, 3]));
  });
  const { tabs, all } = browser([a, b, c]);
  all[0].tabs[0].favIconUrl = "https://a.id/logo.png";
  all[0].tabs[2].favIconUrl = "https://c.id/logo.png";
  const got = (await tabs()).tabs;
  expect(got.map((t) => t.icon)).toEqual(["data:image/png;base64,AQID", undefined, undefined]);
  expect(got.every((t) => t.window === 1)).toBe(true);
  expect(seen.every((url) => url.startsWith("chrome-extension://stowy/_favicon/?"))).toBe(true);
  vi.unstubAllGlobals();
});

it("tetap melaporkan tab terbuka walau jendelanya tidak bisa dimajukan", async () => {
  const { open, chrome } = browser([lain, b]);
  chrome.windows.update.mockRejectedValue(new Error("ditolak"));
  expect((await open([[a]], [[b]])).results).toEqual([{ item: a, outcome: "opened" }]);
  expect((await open([[b]])).results).toEqual([{ item: b, outcome: "alreadyOpen" }]);
});
