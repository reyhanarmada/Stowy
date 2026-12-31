import * as api from "../api";
import { t, type Text } from "../i18n";

const BUTTONS: { name: Text; tone: string; path: string; act: () => void }[] = [
  { name: "Close", tone: "close", path: "M3.5 3.5l5 5m0-5l-5 5", act: () => api.requestClose() },
  { name: "Minimize", tone: "minimize", path: "M3 6h6", act: () => api.minimizeWindow() },
  { name: "Maximize or restore", tone: "maximize", path: "M6 3v6M3 6h6", act: () => api.toggleMaximize() },
];

/** Tidak masuk urutan Tab, sama seperti bilah judul Windows. Alt+F4 dan tombol Win tetap berlaku. */
export function WindowButtons() {
  return (
    <div className="lights" data-tauri-drag-region>
      {BUTTONS.map(({ name, tone, path, act }) => (
        <button key={tone} type="button" className={`light ${tone}`} tabIndex={-1} aria-label={t(name)} title={t(name)} onClick={act}>
          <svg viewBox="0 0 12 12" aria-hidden="true">
            <circle cx="6" cy="6" r="6" />
            <path d={path} />
          </svg>
        </button>
      ))}
    </div>
  );
}
