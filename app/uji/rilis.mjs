// Membangun installer untuk dibagikan. Jalankan dari folder app: node uji/rilis.mjs
// Rust menulis lokasi folder pembuatnya, termasuk nama akun Windows, ke dalam program. Di sini lokasinya disamarkan.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { basename, resolve } from "node:path";

// Tanpa kunci publik, versi ini tidak akan pernah bisa memperbarui dirinya.
if (!JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8")).plugins.updater.pubkey) throw new Error("Kunci publik di tauri.conf.json masih kosong.");

const root = resolve("..");
// Aturan terakhir yang cocok menang, jadi folder proyek ditulis setelah folder pengguna.
const flags = [`--remap-path-prefix=${homedir()}=~`, `--remap-path-prefix=${root}=stowy`];
const env = { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join("\x1f") };
const build = spawnSync("npm run tauri build", { shell: true, stdio: "inherit", env });
if (build.status) process.exit(build.status);

const program = readFileSync(`${root}/target/release/stowy.exe`).toString("latin1").toLowerCase();
const ascii = (s) => Buffer.from(s.toLowerCase()).toString("latin1");
for (const secret of [homedir(), basename(homedir()), root])
  if (program.includes(ascii(secret))) throw new Error(`Program masih memuat "${secret}". Jangan dibagikan.`);

const version = /^version = "(.+)"/m.exec(readFileSync("src-tauri/Cargo.toml", "utf8"))[1];
const name = `Stowy_${version}_x64-setup.exe`;
const file = readFileSync(`${root}/target/release/bundle/nsis/${name}`);
console.log(`${createHash("sha256").update(file).digest("hex")}  ${name}`);
