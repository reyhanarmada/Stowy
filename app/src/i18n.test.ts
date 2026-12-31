import { afterEach, expect, it } from "vitest";
import { applyLanguage, plural, t, TRANSLATIONS } from "./i18n";
import { describeCounts } from "./text";

afterEach(() => applyLanguage("en"));

it("memakai Inggris sebagai bawaan dan Indonesia saat dipilih", () => {
  expect(t("Save session")).toBe("Save session");
  applyLanguage("id");
  expect(t("Save session")).toBe("Simpan sesi");
  expect(document.documentElement.lang).toBe("id");
});

it("membedakan tunggal dan jamak", () => {
  expect(plural(1, "{n} item", "{n} items")).toBe("1 item");
  expect(describeCounts({ file: 1, folder: 2, project: 0, app: 0, tab: 3 })).toBe("1 file, 2 folders, 3 tabs");
});

it("tidak mengisi ulang nama pengguna yang memuat kurung kurawal", () => {
  expect(t("Remove {name} from {workspace}?", { name: "{workspace}", workspace: "Riset" })).toBe("Remove {workspace} from Riset?");
});

it("setiap terjemahan memuat isian yang sama", () => {
  const slots = (s: string) => [...s.matchAll(/\{\w+\}/g)].map(String).sort();
  for (const [en, id] of Object.entries(TRANSLATIONS)) expect(slots(id), en).toEqual(slots(en));
});
