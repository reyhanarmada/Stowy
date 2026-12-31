import { useEffect, useState } from "react";
import * as api from "../api";
import { t, type Text } from "../i18n";
import { go, type Page } from "../nav";
import { Icon } from "./Icon";
import { WindowButtons } from "./WindowButtons";

const SESSIONS: [Page, Text, string][] = [
  ["sessions", "Sessions", "library"],
  ["favorites", "Favorites", "star-filled"],
  ["archive", "Archive", "archive"],
];
const TOOLS: [Page, Text, string][] = [
  ["browser", "Browser tabs", "tab"],
  ["settings", "Settings", "settings"],
  ["feedback", "Feedback", "send"],
];
const CHECK_EVERY = 5000;

export function Sidebar({ page }: { page: Page }) {
  const [connected, setConnected] = useState(false);
  const [version, setVersion] = useState("");

  useEffect(() => {
    void api.getAppInfo().then((info) => setVersion(info.version), () => {});
    // Browser bisa dibuka atau ditutup kapan saja.
    const look = () => void api.getChrome().then((c) => setConnected(c.browsers.length > 0), () => {});
    look();
    const timer = setInterval(look, CHECK_EVERY);
    return () => clearInterval(timer);
  }, []);

  const rows = (list: typeof SESSIONS) =>
    list.map(([to, name, icon]) => (
      <li key={to}>
        <button type="button" className="side-row" aria-current={page === to ? "page" : undefined} title={t(name)} onClick={() => go({ page: to })}>
          <span className={`tile ${to}`}>
            <Icon name={icon} size={16} />
          </span>
          <span className="side-name">{t(name)}</span>
          {to === "browser" && connected && <span className="dot" role="img" aria-label={t("Connected")} title={t("Connected")} />}
        </button>
      </li>
    ));

  return (
    <nav className="side" aria-label={t("Main menu")}>
      <WindowButtons />
      <button type="button" className="button primary side-save" title={t("Save session")} onClick={() => go({ page: "editor" })}>
        <Icon name="add" />
        <span className="side-name">{t("Save session")}</span>
      </button>
      <ul>{rows(SESSIONS)}</ul>
      <ul className="side-tools">{rows(TOOLS)}</ul>
      <p className="side-foot meta" title={version}>
        Stowy {version}
      </p>
    </nav>
  );
}
