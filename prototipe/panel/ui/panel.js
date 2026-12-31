const { invoke } = window.__TAURI__.core;
const cari = document.getElementById("cari");
if (location.hash === "#solid") document.documentElement.classList.add("solid");

// Dua frame: yang pertama digambar, yang kedua memastikan gambar itu sudah dikirim ke layar.
const lapor = (awal) => requestAnimationFrame(() => requestAnimationFrame(() =>
  invoke("siap", { awal, fokus: document.hasFocus() && document.activeElement === cari })));

addEventListener("focus", () => { cari.focus(); cari.select(); lapor(false); });
cari.focus();
lapor(true);

addEventListener("keydown", (e) => {
  if (e.key === "Escape") return invoke("tutup");
  const arah = { ArrowDown: 1, ArrowUp: -1 }[e.key];
  if (!arah) return;
  e.preventDefault();
  const baris = [...document.querySelectorAll("li")];
  const kini = baris.findIndex((b) => b.classList.contains("aktif"));
  baris[kini].classList.remove("aktif");
  baris[(kini + arah + baris.length) % baris.length].classList.add("aktif");
});
