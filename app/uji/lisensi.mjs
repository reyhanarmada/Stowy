// Menyusun THIRD-PARTY-LICENSES.txt dari pustaka yang ikut terpasang bersama Stowy.
// Jalankan dari folder app setiap kali dependensi berubah: node uji/lisensi.mjs
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const run = (args) => {
  const done = spawnSync("cargo", args, { cwd: "..", encoding: "utf8", maxBuffer: 1 << 28 });
  if (done.status !== 0) throw new Error(done.stderr);
  return done.stdout;
};
const TARGET = "x86_64-pc-windows-msvc";
const shipped = new Set(
  run(["tree", "-p", "stowy-app", "-e", "normal", "--target", TARGET, "--prefix", "none", "-f", "{p}"])
    .split("\n")
    .map((line) => line.split(" ").slice(0, 2).join(" ").trim()),
);
const { packages } = JSON.parse(run(["metadata", "--format-version", "1", "--filter-platform", TARGET]));
const rust = packages
  .filter((p) => p.source && shipped.has(`${p.name} v${p.version}`))
  .map((p) => ({ name: p.name, version: p.version, license: p.license, url: p.repository, folder: dirname(p.manifest_path) }));
const web = ["react", "react-dom", "scheduler", "@tauri-apps/api"].map((name) => {
  const folder = join("node_modules", name);
  const p = JSON.parse(readFileSync(join(folder, "package.json"), "utf8"));
  return { name, version: p.version, license: p.license, url: p.repository?.url ?? p.repository, folder };
});

const texts = new Map();
const add = (text, owner) => {
  const clean = text.replaceAll("\r\n", "\n").trim();
  texts.set(clean, [...(texts.get(clean) ?? []), owner]);
};
const missing = [];
const all = [...rust, ...web].sort((a, b) => a.name.localeCompare(b.name));
for (const p of all) {
  const files = existsSync(p.folder) ? readdirSync(p.folder).filter((f) => /^(licen[cs]e|copying|notice|unlicense)/i.test(f)) : [];
  const read = files.flatMap((f) => {
    try {
      return [readFileSync(join(p.folder, f), "utf8")];
    } catch {
      return []; // folder bernama LICENSES
    }
  });
  if (!read.length) missing.push(`${p.name} ${p.version}`);
  read.forEach((text) => add(text, `${p.name} ${p.version}`));
}
add(readFileSync("src/fonts/OFL.txt", "utf8"), "Schibsted Grotesk");
add(readFileSync("src/icons/LICENSE.txt", "utf8"), "Fluent UI System Icons");

const line = "=".repeat(80);
const out = [
  "Stowy uses the following third-party libraries and assets. Stowy's own license is in the LICENSE file.",
  "The source code of each library, including those under MPL-2.0, is available at its listed address.",
  "",
  ...all.map((p) => `- ${p.name} ${p.version} (${p.license}) ${p.url ?? ""}`.trimEnd()),
  "- Schibsted Grotesk (OFL-1.1) https://github.com/schibsted/schibsted-grotesk",
  "- Fluent UI System Icons (MIT) https://github.com/microsoft/fluentui-system-icons",
  ...[...texts].flatMap(([text, owners]) => ["", line, owners.join(", "), line, "", text]),
  "",
];
writeFileSync("../THIRD-PARTY-LICENSES.txt", out.join("\n"));
console.log(`${all.length} pustaka, ${texts.size} teks lisensi`);
if (missing.length) console.log(`Tanpa berkas lisensi di paketnya: ${missing.join(", ")}`);
