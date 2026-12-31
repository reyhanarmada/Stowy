import { type KeyboardEvent, useCallback, useEffect, useRef, useState } from "react";
import * as api from "../api";
import { Fox } from "../components/Fox";
import { Icon } from "../components/Icon";
import { t } from "../i18n";
import { codeOf, describeCounts, fullTime, message, relativeTime } from "../text";

type Hits = { query: string; items: api.WorkspaceSummary[] };

export function QuickPanel() {
  const [query, setQuery] = useState("");
  const [hits, setHits] = useState<Hits>();
  const [active, setActive] = useState(0);
  const [error, setError] = useState("");
  const [interrupted, setInterrupted] = useState<api.Interrupted[]>([]);
  const [shortcutTaken, setShortcutTaken] = useState(false);
  const input = useRef<HTMLInputElement>(null);
  const latest = useRef("");
  const launching = useRef(false);

  const find = useCallback(async (next: string) => {
    latest.current = next;
    try {
      const items = await api.search(next);
      if (latest.current !== next) return;
      setHits({ query: next, items });
      setActive(0);
      setError("");
    } catch (e) {
      setError(codeOf(e) || "SEARCH_FAILED");
    }
  }, []);

  // Panel tidak dibuat ulang saat dibuka lagi, jadi isinya disegarkan setiap kali mendapat fokus.
  useEffect(() => {
    const open = () => {
      launching.current = false;
      input.current?.focus();
      setQuery("");
      void find("");
      void api.getInterrupted().then(setInterrupted);
      void api.getShortcut().then((s) => setShortcutTaken(s.value !== null && !s.registered));
    };
    open();
    addEventListener("focus", open);
    return () => removeEventListener("focus", open);
  }, [find]);

  useEffect(() => {
    document.getElementById(`hit-${active}`)?.scrollIntoView?.({ block: "nearest" });
  }, [active]);

  const search = (next: string) => {
    setQuery(next);
    void find(next);
  };

  const launch = async (id: string, operationId: string = crypto.randomUUID()) => {
    if (launching.current) return;
    launching.current = true;
    await api.openWindow("result", id, operationId);
    await api.hidePanel();
  };

  const onKeyDown = async (event: KeyboardEvent) => {
    const items = hits?.items ?? [];
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      const step = event.key === "ArrowDown" ? 1 : -1;
      if (items.length) setActive((active + step + items.length) % items.length);
    } else if (event.key === "Enter") {
      // Daftar di layar bisa tertinggal dari ketikan. Jangan sampai membuka ruang kerja yang salah.
      const chosen = hits?.query === query ? items[active] : (await api.search(query))[0];
      if (chosen) await launch(chosen.id);
    } else if (event.key === "Escape") {
      if (query) search("");
      else await api.hidePanel();
    }
  };

  const items = hits?.items ?? [];
  const empty = !error && hits?.query === "" && query === "" && items.length === 0;

  return (
    <div className="panel">
      <header className="panel-head">
        <div className="row">
          <span className="brand grow">Stowy</span>
          <button className="icon-button" aria-label={t("Collection")} title={t("Collection")} onClick={() => api.openWindow("collection")}>
            <Icon name="library" />
          </button>
          <button className="icon-button" aria-label={t("Settings")} title={t("Settings")} onClick={() => api.openWindow("settings")}>
            <Icon name="settings" />
          </button>
        </div>
        <div className="peek">
          <Fox pose="melambai" width={190} />
        </div>
        <h1>{t("Where were you?")}</h1>
      </header>
      <main className="panel-main">
        <div className="search">
          <Icon name="search" />
          <input
            ref={input}
            className="field"
            role="combobox"
            aria-label={t("Search workspaces")}
            aria-expanded={items.length > 0}
            aria-controls="hits"
            aria-activedescendant={items.length ? `hit-${active}` : undefined}
            placeholder={t("Search names, notes, or files")}
            autoComplete="off"
            spellCheck={false}
            value={query}
            onChange={(e) => search(e.target.value)}
            onKeyDown={onKeyDown}
          />
        </div>
        {interrupted.slice(0, 1).map((op) => (
          <div className="notice" role="status" key={op.operationId}>
            <Icon name="warning" />
            <span className="grow">{t("Your last session was interrupted")}</span>
            <button className="button small" onClick={() => launch(op.workspaceId, op.operationId)}>
              {t("Review results")}
            </button>
          </div>
        ))}
        {shortcutTaken && (
          <div className="notice" role="status">
            <Icon name="warning" />
            <span className="grow">{t("That shortcut is already in use.")}</span>
            <button className="button small" onClick={() => api.openWindow("settings")}>
              {t("Change shortcut")}
            </button>
          </div>
        )}
        {error && (
          <div className="notice danger" role="alert">
            <Icon name="error_circle" />
            <span className="grow">{message(error)}</span>
          </div>
        )}
        {empty ? (
          <section className="stack-m">
            <h2>{t("Save the work you want to come back to")}</h2>
            <p>{t("Stowy saves the locations of the files and folders you choose. Save any document changes in their own apps.")}</p>
            <div>
              <button className="button primary" onClick={() => api.openWindow("editor")}>
                {t("Save session")}
              </button>
            </div>
          </section>
        ) : (
          !error && (
            <>
              <div className="row">
                <h3 className="grow">{query ? t("Search results") : t("Recent")}</h3>
                <button className="button small" onClick={() => api.openWindow("editor")}>
                  <Icon name="add" />
                  {t("Save session")}
                </button>
              </div>
              <ul className="panel-list" id="hits" role="listbox" aria-label={t("Workspaces")}>
                {items.map((w, i) => (
                  <li
                    key={w.id}
                    id={`hit-${i}`}
                    role="option"
                    aria-selected={i === active}
                    className={i === active ? "option gradient" : "option"}
                    // Fokus tetap di kolom pencarian supaya panah dan Enter terus bekerja.
                    onMouseDown={(e) => e.preventDefault()}
                    onClick={() => setActive(i)}
                  >
                    <span className="bag">
                      <Icon name={`${w.icon}-filled`} size={24} />
                    </span>
                    <span className="grow">
                      <span className="row gap-s">
                        <span className="name">{w.name}</span>
                        {w.favorite && <Icon name="star-filled" size={14} />}
                      </span>
                      <p className="meta">{describeCounts(w.counts)}</p>
                      {i === active && w.note && <p className="note">{w.note}</p>}
                    </span>
                    {i === active ? (
                      <span className="button small" aria-hidden="true" onClick={() => launch(w.id)}>
                        {t("Resume")}
                      </span>
                    ) : (
                      <span className="meta" title={fullTime(w.updatedAt)}>
                        {relativeTime(w.updatedAt)}
                      </span>
                    )}
                  </li>
                ))}
              </ul>
              {query && hits?.query === query && items.length === 0 && (
                <p role="status">{t("No workspaces match your search.")}</p>
              )}
            </>
          )
        )}
      </main>
      <footer className="panel-foot" aria-hidden="true">
        <span>
          <kbd>↑ ↓</kbd> {t("Choose")}
        </span>
        <span>
          <kbd>Enter</kbd> {t("Resume")}
        </span>
        <span>
          <kbd>Esc</kbd> {t(query ? "Clear" : "Close")}
        </span>
      </footer>
    </div>
  );
}
