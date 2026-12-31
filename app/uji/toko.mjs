// Membuat paket ekstensi untuk Chrome Web Store. Jalankan dari folder app: node uji/toko.mjs
// "key" dibuang, karena toko memberi pengenalnya sendiri.
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const out = resolve("../target/toko");
const folder = join(out, "extension");
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
cpSync("../extension", folder, { recursive: true });
const { key, ...manifest } = JSON.parse(readFileSync(join(folder, "manifest.json"), "utf8"));
writeFileSync(join(folder, "manifest.json"), JSON.stringify(manifest, null, 2));

const zip = join(out, `stowy-extension-${manifest.version}.zip`);
// tar bawaan Windows. Compress-Archive menulis lokasi dengan garis miring terbalik.
const tar = join(process.env.SystemRoot, "System32", "tar.exe");
const done = spawnSync(tar, ["-a", "-c", "-f", zip, "-C", folder, "manifest.json", "background.js", "icons"], { stdio: "inherit" });
if (done.status) process.exit(1);
rmSync(folder, { recursive: true });
console.log(zip);
