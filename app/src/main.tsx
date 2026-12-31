import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { getLanguage, onLanguage, pageReady, routeOf, type Screen } from "./api";
import { App } from "./App";
import { applyLanguage } from "./i18n";
import { QuickPanel } from "./screens/QuickPanel";
import "./theme.css";

const params = new URLSearchParams(location.hash.slice(1));
const screen = params.get("screen") ?? "panel";
const start = routeOf({ screen: screen as Screen, workspace: params.get("workspace"), operation: params.get("operation") });

document.documentElement.dataset.screen = screen === "panel" ? "panel" : "main";
// Menu klik kanan bawaan browser hanya berguna di kolom teks.
addEventListener("contextmenu", (event) => {
  if (!(event.target as HTMLElement).closest("input, textarea")) event.preventDefault();
});

/** Menggambar ulang tanpa memuat ulang, jadi draf yang sedang diisi tetap ada saat bahasa berganti. */
function Root() {
  const [, redraw] = useState(0);
  useEffect(() => {
    const stop = onLanguage((language) => {
      applyLanguage(language);
      redraw((n) => n + 1);
    });
    return () => void stop.then((f) => f());
  }, []);
  return screen === "panel" ? <QuickPanel /> : <App start={start} />;
}

const open = async () => {
  // Data yang tidak terbaca tidak boleh menahan jendela, jadi pakai bahasa bawaan.
  applyLanguage(await getLanguage().catch(() => "en" as const));
  createRoot(document.getElementById("root")!).render(<Root />);
  // Jendela tersembunyi bisa menahan requestAnimationFrame, jadi ada batas waktunya.
  const painted = new Promise((done) => {
    requestAnimationFrame(() => requestAnimationFrame(done));
    setTimeout(done, 150);
  });
  await Promise.all([document.fonts.ready, painted]);
  await pageReady();
};
void open();
