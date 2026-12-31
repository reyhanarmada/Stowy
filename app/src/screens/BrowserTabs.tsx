import { useEffect, useState } from "react";
import * as api from "../api";
import { Icon } from "../components/Icon";
import { t, type Text } from "../i18n";
import { back } from "../nav";
import { codeOf, message } from "../text";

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

export function BrowserTabs({ over }: { over?: boolean }) {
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
    <div className="scroll">
      <header className="page-head">
        {over && (
          <button type="button" className="back" onClick={back}>
            <Icon name="arrow_left" size={16} />
            {t("Back")}
          </button>
        )}
        <h1>{t("Browser tabs")}</h1>
      </header>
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
            "Stowy only reads tab titles, addresses, and site icons, when you save or resume a session. It doesn't read page contents, history, or incognito windows.",
          )}
        </p>
      </div>
    </div>
  );
}
