import { afterEach, expect, it, vi } from "vitest";
import config from "../src-tauri/tauri.conf.json?raw";
import { isNewer, latestVersion, RELEASES } from "./update";

afterEach(() => vi.unstubAllGlobals());
const answer = (body: unknown, ok = true) => vi.stubGlobal("fetch", vi.fn(async () => ({ ok, json: async () => body })));

it("membandingkan nomor versi, bukan urutan huruf", () => {
  const order = ["0.1.0-alpha.9", "0.1.0-alpha.10", "0.1.0-beta.1", "0.1.0", "0.1.1-alpha.1", "0.2.0", "1.0.0"];
  order.slice(1).forEach((v, i) => {
    expect(isNewer(v, order[i])).toBe(true);
    expect(isNewer(order[i], v)).toBe(false);
  });
  expect(isNewer("1.0.0", "1.0.0")).toBe(false);
});

it("mengambil versi tertinggi dan melewati draf serta tag asing", async () => {
  answer([{ tag_name: "v0.1.0-alpha.11" }, { tag_name: "v0.1.0-alpha.12" }, { tag_name: "v9.0.0", draft: true }, { tag_name: "coba" }]);
  expect(await latestVersion()).toBe("0.1.0-alpha.12");
});

it("gagal bila GitHub menolak atau tidak punya rilis", async () => {
  answer({ message: "rate limit" }, false);
  await expect(latestVersion()).rejects.toThrow();
  answer([]);
  await expect(latestVersion()).rejects.toThrow();
});

it("hanya daftar rilis yang boleh dihubungi", () => {
  const connect = /connect-src ([^;"]*)/.exec(config)![1].split(" ");
  expect(connect).toEqual(["ipc:", "http://ipc.localhost", RELEASES]);
});
