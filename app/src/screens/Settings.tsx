import { useEffect, useState } from "react";
import * as api from "../api";
import { Icon } from "../components/Icon";
import { type Language, t, type Text } from "../i18n";
import { codeOf, message, shortcutLabel } from "../text";
import { isNewer, latestVersion } from "../update";

const DEFAULT = "ctrl+alt+space";
const NAMED: Record<string, string> = {
  Space: "space",
  ArrowUp: "up",
  ArrowDown: "down",
  ArrowLeft: "left",
  ArrowRight: "right",
  Home: "home",
  End: "end",
  PageUp: "pageup",
  PageDown: "pagedown",
  Insert: "insert",
};
const MODIFIERS = ["Control", "Alt", "AltGraph", "Shift", "Meta"];

function keyName(code: string) {
  return NAMED[code] ?? /^(?:Key([A-Z])|Digit(\d)|(F\d{1,2}))$/.exec(code)?.slice(1).find(Boolean)?.toLowerCase();
}

const THEMES: [api.Theme, Text][] = [
  ["system", "Match Windows"],
  ["light", "Light"],
  ["dark", "Dark"],
];

/** Nama bahasa ditulis dalam bahasanya sendiri, supaya selalu bisa ditemukan. */
const LANGUAGES: [Language, string][] = [
  ["en", "English"],
  ["id", "Bahasa Indonesia"],
];

export function Settings() {
  const [language, setLanguage] = useState<Language>();
  const [languageError, setLanguageError] = useState("");
  const [theme, setTheme] = useState<api.Theme>();
  const [themeError, setThemeError] = useState("");
  const [shortcut, setShortcut] = useState<{ value: string | null; registered: boolean }>();
  const [recording, setRecording] = useState(false);
  const [hint, setHint] = useState("");
  const [info, setInfo] = useState<Awaited<ReturnType<typeof api.getAppInfo>>>();

  useEffect(() => {
    void api.getLanguage().then(setLanguage, (e) => setLanguageError(message(codeOf(e))));
    void api.getTheme().then(setTheme, (e) => setThemeError(message(codeOf(e))));
    void api.getShortcut().then(setShortcut);
    void api.getAppInfo().then(setInfo);
  }, []);

  // Semua jendela, termasuk ini, berganti bahasa lewat kejadian dari host.
  const pickLanguage = async (value: Language) => {
    try {
      await api.setLanguage(value);
      setLanguage(value);
      setLanguageError("");
    } catch (e) {
      setLanguageError(message(codeOf(e)));
    }
  };

  const pickTheme = async (value: api.Theme) => {
    try {
      await api.setTheme(value);
      setTheme(value);
      setThemeError("");
    } catch (e) {
      setThemeError(message(codeOf(e)));
    }
  };

  const save = async (value: string | null) => {
    setRecording(false);
    setHint("");
    try {
      await api.setShortcut(value);
      setShortcut({ value, registered: value !== null });
    } catch (e) {
      const code = codeOf(e);
      setHint(code === "E01" ? `${message(code)} ${t("Your previous shortcut hasn't changed.")}` : message(code));
    }
  };

  useEffect(() => {
    if (!recording) return;
    const record = (event: KeyboardEvent) => {
      event.preventDefault();
      if (MODIFIERS.includes(event.key)) return;
      const { ctrlKey, altKey, shiftKey, metaKey } = event;
      if (event.key === "Escape") {
        setRecording(false);
        return setHint("");
      }
      const key = keyName(event.code);
      if (!key) return setHint(t("This key can't be used."));
      if (!ctrlKey && !altKey && !metaKey) return setHint(t("Include Ctrl, Alt, or Win."));
      // Ctrl atau Alt dengan satu tombol adalah perintah umum seperti salin, tempel, dan tutup jendela.
      const single = !metaKey && [ctrlKey, altKey, shiftKey].filter(Boolean).length === 1;
      if (single && (!/^f\d/.test(key) || (altKey && key === "f4")))
        return setHint(t("Other apps usually use this combination. Add one more key, such as Ctrl + Alt + S."));
      void save([ctrlKey && "ctrl", altKey && "alt", shiftKey && "shift", metaKey && "super", key].filter(Boolean).join("+"));
    };
    addEventListener("keydown", record);
    return () => removeEventListener("keydown", record);
  }, [recording]);

  return (
    <div className="window">
      <main className="body settings">
        <h1>{t("Settings")}</h1>
        <section className="stack-s">
          <h3 id="theme">{t("Theme")}</h3>
          <div className="card pad stack-m">
            <div className="row wrap gap-s" role="group" aria-labelledby="theme">
              {THEMES.map(([value, name]) => (
                <button key={value} className="chip" aria-pressed={theme === value} onClick={() => pickTheme(value)}>
                  {t(name)}
                </button>
              ))}
            </div>
            {themeError && (
              <div className="notice" role="alert">
                <Icon name="warning" />
                <span className="grow">{themeError}</span>
              </div>
            )}
          </div>
        </section>
        <section className="stack-s">
          <h3 id="language">{t("Language")}</h3>
          <div className="card pad stack-m">
            <div className="row wrap gap-s" role="group" aria-labelledby="language">
              {LANGUAGES.map(([value, name]) => (
                <button key={value} className="chip" lang={value} aria-pressed={language === value} onClick={() => pickLanguage(value)}>
                  {name}
                </button>
              ))}
            </div>
            {languageError && (
              <div className="notice" role="alert">
                <Icon name="warning" />
                <span className="grow">{languageError}</span>
              </div>
            )}
          </div>
        </section>
        <Browser />
        <section className="stack-s">
          <h3>{t("Quick panel")}</h3>
          <div className="card pad stack-m">
            <div className="row wrap">
              <span className="grow">
                {recording ? (
                  <strong role="status">{t("Press a new combination, or Esc to cancel")}</strong>
                ) : shortcut?.value ? (
                  <kbd className="big">{shortcutLabel(shortcut.value)}</kbd>
                ) : (
                  shortcut && t("No shortcut")
                )}
              </span>
              {!recording && (
                <button
                  className="button small"
                  onClick={() => {
                    setHint("");
                    setRecording(true);
                  }}
                >
                  {t("Change shortcut")}
                </button>
              )}
              {!recording && shortcut?.value && (
                <button className="button small" onClick={() => save(null)}>
                  {t("Remove shortcut")}
                </button>
              )}
              {!recording && shortcut && shortcut.value !== DEFAULT && (
                <button className="button small" onClick={() => save(DEFAULT)}>
                  {t("Reset to default")}
                </button>
              )}
            </div>
            {shortcut?.value && !shortcut.registered && !hint && (
              <div className="notice" role="status">
                <Icon name="warning" />
                <span className="grow">{t("Another app is using this shortcut. Choose a different one or open Stowy from the tray.")}</span>
              </div>
            )}
            {hint && (
              <div className="notice" role="alert">
                <Icon name="warning" />
                <span className="grow">{hint}</span>
              </div>
            )}
            <p className="note">
              {t("This shortcut opens Stowy from any app. The same command won't work in other apps.")}
            </p>
          </div>
        </section>
        {info && <Updates {...info} />}
        <section className="stack-s">
          <h3>{t("Feedback")}</h3>
          <div className="card pad stack-m">
            <div className="row wrap gap-s">
              <button className="button" onClick={() => api.openFeedback("bug").catch((e) => setHint(message(codeOf(e))))}>
                {t("Report a bug")}
              </button>
              <button className="button" onClick={() => api.openFeedback("idea").catch((e) => setHint(message(codeOf(e))))}>
                {t("Suggest an idea")}
              </button>
            </div>
            <p className="note">
              {t(
                "A GitHub form opens in your browser with only your Stowy and Windows versions filled in. Anyone can read reports, so leave out private file names.",
              )}
            </p>
          </div>
        </section>
      </main>
    </div>
  );
}

function Updates({ version, windows }: { version: string; windows: string }) {
  const [latest, setLatest] = useState<string>();
  const [checking, setChecking] = useState(false);
  const [installing, setInstalling] = useState(false);
  const [failed, setFailed] = useState(false);
  const [error, setError] = useState("");

  const install = async (target: string) => {
    setInstalling(true);
    setFailed(false);
    setError("");
    await api.installUpdate(target).catch((e) => {
      setFailed(true);
      setError(message(codeOf(e)));
    });
    setInstalling(false);
  };

  const check = async () => {
    setChecking(true);
    setFailed(false);
    setError("");
    setLatest(undefined);
    await latestVersion().then(setLatest, () =>
      setError(t("Couldn't check for updates. Check your internet connection, then try again.")),
    );
    setChecking(false);
  };

  const available = !!latest && isNewer(latest, version);
  return (
    <section className="stack-s">
      <h3>{t("Updates")}</h3>
      <div className="card pad stack-m">
        <div className="row wrap">
          <span className="grow">
            Stowy {version}, Windows {windows}
          </span>
          <button className="button small" disabled={checking || installing} onClick={check}>
            {t("Check for updates")}
          </button>
        </div>
        {(checking || latest) && (
          <div className="row wrap">
            <strong className="grow" role="status">
              {checking
                ? t("Checking…")
                : installing
                  ? t("Downloading. Stowy will close, install the update, then open again.")
                  : available
                  ? t("Stowy {version} is available.", { version: latest })
                  : t("You have the latest version.")}
            </strong>
            {available && !installing && (
              <button className="button primary" onClick={() => install(latest)}>
                {t("Update now")}
              </button>
            )}
          </div>
        )}
        {error && (
          <div className="notice" role="alert">
            <Icon name="warning" />
            <span className="grow">{error}</span>
            {failed && (
              <button className="button small" onClick={() => api.openReleases().catch((e) => setError(message(codeOf(e))))}>
                {t("Open download page")}
              </button>
            )}
          </div>
        )}
        <p className="note">
          {t("Stowy contacts GitHub only when you click these buttons, and sends nothing about your workspaces. Updates are only installed after their signature is checked.")}
        </p>
      </div>
    </section>
  );
}

/** Nama tombol di browser tetap seperti aslinya, dan letaknya mengikuti kalimat. */
function Step({ text, name }: { text: Text; name: string }) {
  const [before, after] = t(text, { page: "\n", button: "\n" }).split("\n");
  return (
    <>
      {before}
      <strong>{name}</strong>
      {after}
    </>
  );
}

const CHECK_EVERY = 2000;

function Browser() {
  const [chrome, setChrome] = useState<api.Chrome>();
  const [error, setError] = useState("");
  const [copied, setCopied] = useState(false);

  const load = () => api.getChrome().then(setChrome, (e) => setError(message(codeOf(e))));
  useEffect(() => void load(), []);
  // Statusnya berubah di browser, jadi ditanyakan berkala selama bagian ini terbuka.
  useEffect(() => {
    if (!chrome?.enabled) return;
    const timer = setInterval(load, CHECK_EVERY);
    return () => clearInterval(timer);
  }, [chrome?.enabled]);

  const turn = async (on: boolean) => {
    setError("");
    await api.setChrome(on).catch((e) => setError(message(codeOf(e))));
    await load();
  };

  const connected = !!chrome?.browsers.length;
  return (
    <section className="stack-s">
      <h3>{t("Browser tabs")}</h3>
      <div className="card pad stack-m">
        {chrome && (
          <div className="row wrap">
            <span className="grow" role="status">
              {connected
                ? t("Connected: {browsers}", { browsers: chrome.browsers.join(", ") })
                : chrome.enabled
                  ? t("Waiting for the Stowy extension in your browser…")
                  : t("You can't choose browser tabs one by one yet.")}
            </span>
            <button className={chrome.enabled ? "button small" : "button primary"} onClick={() => turn(!chrome.enabled)}>
              {chrome.enabled ? t("Disconnect") : t("Connect browser")}
            </button>
          </div>
        )}
        {chrome?.outdated && (
          <div className="notice" role="alert">
            <Icon name="warning" />
            <span className="grow">{t("Stowy and its extension are on different versions. Reload the Stowy extension on your browser's extensions page.")}</span>
          </div>
        )}
        {error && (
          <div className="notice" role="alert">
            <Icon name="warning" />
            <span className="grow">{error}</span>
          </div>
        )}
        {chrome?.enabled && (
          <details key={String(connected)} open={!connected}>
            <summary>{connected ? t("Install in another browser or profile") : t("How to install the extension")}</summary>
            <ol className="steps">
              <li>
                <Step text="Open {page} in Chrome or another Chromium browser." name="chrome://extensions" />
              </li>
              <li>
                <Step text="Turn on {button} in the top right, and keep it on." name="Developer mode" />
              </li>
              <li>
                <Step text="Click {button}, then choose this folder:" name="Load unpacked" />
                <span className="row wrap gap-s">
                  <code className="grow">{chrome.folder}</code>
                  <button
                    className="button small"
                    onClick={() => navigator.clipboard.writeText(chrome.folder).then(() => setCopied(true))}
                  >
                    {copied ? t("Copied") : t("Copy location")}
                  </button>
                </span>
              </li>
            </ol>
          </details>
        )}
        <p className="note">
          {t(
            "Stowy only reads tab titles and addresses, when you save or resume a session. It doesn't read page contents, history, or incognito windows.",
          )}
        </p>
      </div>
    </section>
  );
}
