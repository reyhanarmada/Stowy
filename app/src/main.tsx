import { type ReactNode, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { getLanguage, onLanguage, pageReady } from "./api";
import { TitleBar } from "./components/TitleBar";
import { applyLanguage, t } from "./i18n";
import { Collection } from "./screens/Collection";
import { Editor } from "./screens/Editor";
import { QuickPanel } from "./screens/QuickPanel";
import { ResumeResult } from "./screens/ResumeResult";
import { Settings } from "./screens/Settings";
import "./theme.css";

const params = new URLSearchParams(location.hash.slice(1));
const screen = params.get("screen") ?? "panel";
const workspace = params.get("workspace") ?? undefined;
const operation = params.get("operation") ?? "";

const screens: Record<string, () => ReactNode> = {
  panel: () => <QuickPanel />,
  editor: () => <Editor workspaceId={workspace} />,
  collection: () => <Collection />,
  settings: () => <Settings />,
  result: () => <ResumeResult workspaceId={workspace ?? ""} operationId={operation} />,
};

document.documentElement.dataset.screen = screen;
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
  const page = (screens[screen] ?? screens.panel)();
  if (screen === "panel") return page;
  return (
    <>
      <TitleBar title={screen === "collection" ? t("Collection") : undefined} />
      <div className="page">{page}</div>
    </>
  );
}

const start = async () => {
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
void start();
