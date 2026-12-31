import type { CommandError, Item, ItemKind, ItemResult, WorkspaceSummary } from "./api";
import { locale, plural, t, type Text } from "./i18n";

const MESSAGES: Record<string, Text> = {
  E01: "That shortcut is already in use.",
  E02: "Your browser isn't connected yet. Open it, then try again.",
  E06: "Stowy couldn't confirm the session was saved. Check Sessions before saving again.",
  E07: "The file isn't at its last location.",
  APP_MISSING: "This app can't be opened. It may have been uninstalled or moved.",
  APP_FAILED: "Windows couldn't open this app yet. Wait a moment, then try again.",
  TAB_FAILED: "The browser couldn't open this tab.",
  IMAGE_INVALID: "This image couldn't be read. Try a PNG, JPG, or WebP file.",
  CHROME_FAILED: "The browser connection couldn't be set up. Try again.",
  UPDATE_BUSY: "Stowy is still opening items, or a session isn't saved yet. Finish that first, then update.",
  UPDATE_FAILED: "The update couldn't be installed. Your current version still works. Try again, or download it yourself.",
  E08: "No app is available to open this, or access was denied.",
  E09: "The app hasn't responded yet.",
  E10: "This session has changed.",
  E15: "Your local data can't be read. Stowy hasn't changed or overwritten it.",
  BLOCKED: "This type of file can't be saved.",
  NOT_LOCAL: "Stowy only supports locations on this computer's own drives for now.",
  DENIED: "Windows denied access to this location.",
  NAME_EMPTY: "Give this session a name.",
  NAME_TOO_LONG: "Names can be up to 80 characters.",
  NOTE_TOO_LONG: "Notes can be up to 500 characters.",
  NO_ITEMS: "Choose at least one item.",
  TOO_MANY_ITEMS: "A session can hold up to 200 items.",
  NAME_TAKEN: "Another session already has this name.",
  NOT_FOUND: "This session no longer exists.",
  ARCHIVED: "This session is archived. Restore it from Archive first.",
  BUSY: "This session is being opened. Wait until it finishes.",
  DISK_FULL: "The disk is full. The session hasn't been saved.",
};

export const codeOf = (error: unknown) => (error as CommandError)?.code ?? "";
export const message = (code: string) => t(MESSAGES[code] ?? "That didn't work. Try again.");

export function resultMessage(item: Item, { outcome, reason }: ItemResult) {
  if (item.kind === "tab" && reason === "E08") return message("TAB_FAILED");
  if (item.kind !== "app" || reason === "E09") return message(reason ?? "");
  return message(outcome === "failed" ? "APP_FAILED" : "APP_MISSING");
}

const KINDS: [ItemKind, Text, Text][] = [
  ["file", "{n} file", "{n} files"],
  ["folder", "{n} folder", "{n} folders"],
  ["project", "{n} project", "{n} projects"],
  ["app", "{n} app", "{n} apps"],
  ["tab", "{n} tab", "{n} tabs"],
];
export const describeCounts = (counts: WorkspaceSummary["counts"]) =>
  KINDS.filter(([kind]) => counts[kind] > 0)
    .map(([kind, one, many]) => plural(counts[kind], one, many))
    .join(", ");

const DAY = 24 * 3600 * 1000;
export function relativeTime(at: number, now = Date.now()) {
  const midnight = (t: number) => new Date(t).setHours(0, 0, 0, 0);
  const days = Math.round((midnight(at) - midnight(now)) / DAY);
  if (days < -6) return new Date(at).toLocaleDateString(locale(), { day: "numeric", month: "short", year: "numeric" });
  return days === 0 ? t("Today") : days === -1 ? t("Yesterday") : t("{n} days ago", { n: -days });
}

export const updated = (at: number) => {
  const when = relativeTime(at);
  return t("Updated {when}", { when: when[0].toLowerCase() + when.slice(1) });
};

export const fullTime = (at: number) => new Date(at).toLocaleString(locale(), { dateStyle: "long", timeStyle: "short" });

export const shortcutLabel = (value: string) =>
  value
    .split("+")
    .map((key) => (key === "super" ? "Win" : key[0].toUpperCase() + key.slice(1)))
    .join(" + ");
