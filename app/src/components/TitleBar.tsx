import { useEffect } from "react";
import * as api from "../api";
import { t, type Text } from "../i18n";
import { Icon } from "./Icon";

const BUTTONS: { name: Text; tone: string; path: string; act: () => void }[] = [
  { name: "Close", tone: "close", path: "M3.5 3.5l5 5m0-5l-5 5", act: () => api.requestClose() },
  { name: "Minimize", tone: "minimize", path: "M3 6h6", act: () => api.minimizeWindow() },
  { name: "Maximize or restore", tone: "maximize", path: "M6 3v6M3 6h6", act: () => api.toggleMaximize() },
];

/** Layar dengan draf yang belum disimpan bisa menahannya lewat preventDefault. */
export const BACK = "stowy-back";
const back = () => {
  if (dispatchEvent(new Event(BACK, { cancelable: true }))) void api.goBack();
};

/** Tombol bulat tidak masuk urutan Tab, sama seperti bilah judul Windows. Alt+F4 dan tombol Win tetap berlaku. */
export function TitleBar({ title }: { title?: string }) {
  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if (event.altKey && event.key === "ArrowLeft" && !document.querySelector("dialog[open]")) {
        event.preventDefault();
        back();
      }
    };
    addEventListener("keydown", press);
    return () => removeEventListener("keydown", press);
  }, []);
  return (
    <div className="titlebar" data-tauri-drag-region>
      {BUTTONS.map(({ name, tone, path, act }) => (
        <button key={tone} type="button" className={`light ${tone}`} tabIndex={-1} aria-label={t(name)} title={t(name)} onClick={act}>
          <svg viewBox="0 0 12 12" aria-hidden="true">
            <circle cx="6" cy="6" r="6" />
            <path d={path} />
          </svg>
        </button>
      ))}
      <button type="button" className="back" title={t("Back (Alt + left arrow)")} onClick={back}>
        <Icon name="arrow_left" size={16} />
        {t("Back")}
      </button>
      <span data-tauri-drag-region>{title}</span>
    </div>
  );
}
