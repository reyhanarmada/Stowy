// Menandatangani installer dan menulis latest.json, yang dibaca tombol Update now.
// Jalankan sendiri dari folder app, karena butuh kata sandi kunci rahasia: node uji/tandatangani.mjs
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join, resolve } from "node:path";

const stop = (text) => {
  console.error(`\n${text}`);
  process.exit(1);
};
const key = process.env.STOWY_KEY ?? join(homedir(), ".tauri", "stowy.key");
const version = /^version = "(.+)"/m.exec(readFileSync("src-tauri/Cargo.toml", "utf8"))[1];
const { pubkey } = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8")).plugins.updater;
const name = `Stowy_${version}_x64-setup.exe`;
const folder = resolve("../target/release/bundle/nsis");
const installer = join(folder, name);

if (!existsSync(installer)) stop(`Installer belum ada: ${installer}`);
if (!existsSync(key) || !existsSync(`${key}.pub`)) stop(`Kunci belum ada: ${key}`);
// Dengan kunci lain, semua Stowy yang sudah terpasang akan menolak pembaruannya.
if (readFileSync(`${key}.pub`, "utf8").trim() !== pubkey) stop("Kunci ini bukan pasangan kunci publik di tauri.conf.json.");

function askPassword() {
  if (!process.stdin.isTTY) stop("Jalankan langsung di terminal, supaya kata sandinya bisa diketik.");
  process.stdout.write("Kata sandi kunci (tidak terlihat saat diketik): ");
  process.stdin.setRawMode(true);
  return new Promise((done) => {
    let typed = "";
    process.stdin.setEncoding("utf8").on("data", (keys) => {
      for (const c of keys) {
        if (c === "\u0003") process.exit(1);
        if (c === "\r" || c === "\n") {
          process.stdin.setRawMode(false).pause();
          console.log();
          return done(typed);
        }
        typed = c === "\b" || c === "\u007f" ? typed.slice(0, -1) : typed + c;
      }
    });
  });
}

const password = process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD ?? (await askPassword());
const args = ["node_modules/@tauri-apps/cli/tauri.js", "signer", "sign", "-f", key, "--app-version", version, installer];
const env = { ...process.env, TAURI_SIGNING_PRIVATE_KEY_PASSWORD: password };
const signed = spawnSync(process.execPath, args, { env, encoding: "utf8" });
if (signed.status) stop(/password/i.test(signed.stderr) ? "Kata sandinya salah. Coba lagi." : signed.stderr);

const url = `https://github.com/reyhanarmada/stowy/releases/download/v${version}/${name}`;
const signature = readFileSync(`${installer}.sig`, "utf8");
writeFileSync(join(folder, "latest.json"), JSON.stringify({ version, platforms: { "windows-x86_64": { url, signature } } }, null, 2));
console.log(`Selesai. Unggah dua berkas ini ke rilis v${version}:\n  ${name}\n  latest.json\nFoldernya: ${folder}`);
