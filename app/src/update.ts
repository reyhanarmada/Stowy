/** Satu-satunya alamat internet yang dihubungi Stowy, dan hanya saat pengguna meminta. Izinnya ada di tauri.conf.json. */
export const RELEASES = "https://api.github.com/repos/reyhanarmada/stowy/releases";

const STAGES = ["alpha", "beta", undefined];

function parse(version: string) {
  const found = /^v?(\d+)\.(\d+)\.(\d+)(?:-(alpha|beta)\.(\d+))?$/.exec(version);
  if (!found) return;
  const [, major, minor, patch, stage, number] = found;
  return [+major, +minor, +patch, STAGES.indexOf(stage), +(number ?? 0)];
}

export function isNewer(version: string, than: string) {
  const [a, b] = [parse(version), parse(than)];
  if (!a || !b) return false;
  const at = a.findIndex((n, i) => n !== b[i]);
  return at >= 0 && a[at] > b[at];
}

/** Semua rilis dibaca, karena alamat "latest" milik GitHub melewati versi alpha. */
export async function latestVersion() {
  const answer = await fetch(RELEASES, { cache: "no-store", signal: AbortSignal.timeout(15_000) });
  if (!answer.ok) throw new Error("GitHub");
  const releases: { tag_name: string; draft?: boolean }[] = await answer.json();
  const versions = releases.filter((r) => !r.draft && parse(r.tag_name)).map((r) => r.tag_name.replace(/^v/, ""));
  if (!versions.length) throw new Error("GitHub");
  return versions.reduce((best, v) => (isNewer(v, best) ? v : best));
}
