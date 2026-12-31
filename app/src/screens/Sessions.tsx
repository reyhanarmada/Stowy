import { useCallback, useEffect, useState } from "react";
import * as api from "../api";
import { Banner } from "../components/Banner";
import { Fox } from "../components/Fox";
import { Icon } from "../components/Icon";
import { SessionIcon } from "../components/SessionIcon";
import { t, type Text } from "../i18n";
import { go } from "../nav";
import { codeOf, describeCounts, fullTime, message, updated } from "../text";

type Filter = "sessions" | "favorites" | "archive";
const VIEWS: Record<Filter, { title: Text; empty: Text; has: (w: api.WorkspaceSummary) => boolean }> = {
  sessions: {
    title: "Sessions",
    empty: "No sessions yet. Save the apps, files, and tabs you want to open again.",
    has: (w) => !w.archived,
  },
  favorites: { title: "Favorites", empty: "No favorites yet.", has: (w) => !w.archived && w.favorite },
  archive: { title: "Archive", empty: "Your archive is empty.", has: (w) => w.archived },
};

const resume = (id: string) => go({ page: "result", workspace: id, operation: crypto.randomUUID() });
const show = (id: string) => go({ page: "detail", workspace: id });

export function Sessions({ filter }: { filter: string }) {
  const { title, empty, has } = VIEWS[filter as Filter];
  const [all, setAll] = useState<api.WorkspaceSummary[]>();
  const [query, setQuery] = useState("");
  const [error, setError] = useState("");

  const load = useCallback(async () => {
    try {
      setAll(await api.listWorkspaces());
      setError("");
    } catch (e) {
      setError(codeOf(e) || "LOAD_FAILED");
    }
  }, []);
  // Panel cepat bisa mengubah data, jadi segarkan saat jendela ini aktif lagi.
  useEffect(() => {
    void load();
    addEventListener("focus", load);
    return () => removeEventListener("focus", load);
  }, [load]);

  const restore = async (id: string) => {
    try {
      await api.setArchived(id, false);
      await load();
    } catch (e) {
      setError(codeOf(e) || "ACTION_FAILED");
    }
  };

  const text = query.trim().toLowerCase();
  const found = (all ?? [])
    .filter(has)
    .filter((w) => `${w.name}\n${w.note}`.toLowerCase().includes(text))
    .sort((a, b) => b.updatedAt - a.updatedAt);
  const hero = filter === "sessions" && !text ? found[0] : undefined;
  const cards = hero ? found.slice(1) : found;

  return (
    <div className="scroll">
      <header className="page-head">
        <h1 className="grow">{t(title)}</h1>
        <div className="search">
          <Icon name="search" />
          <input
            className="field"
            aria-label={t("Search sessions")}
            placeholder={t("Search names or notes")}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
        </div>
      </header>
      {error && (
        <div className="notice danger" role="alert">
          <Icon name="error_circle" />
          <span className="grow">{message(error)}</span>
        </div>
      )}
      {hero && (
        <Banner banner={hero.banner} className="hero">
          <div className="hero-text">
            <p>{t("Pick up where you left off")}</p>
            <h2>
              <button type="button" className="link" onClick={() => show(hero.id)}>
                {hero.name}
              </button>
            </h2>
            <p className="clamp">{hero.note || describeCounts(hero.counts)}</p>
            <button type="button" className="button on-banner" onClick={() => resume(hero.id)}>
              {t("Resume")}
            </button>
          </div>
        </Banner>
      )}
      {cards.length > 0 && (
        <section className="stack-s">
          {hero && <h3>{t("Other sessions")}</h3>}
          <ul className="cards" aria-label={t("Session list")}>
            {cards.map((w) => (
              <li key={w.id} className="session-card">
                <Banner banner={w.banner} />
                <div className="session-body">
                  <div className="row gap-s">
                    <SessionIcon icon={w.icon} image={w.image} size={36} />
                    <div className="grow">
                      <h3 className="name">
                        <button type="button" className="link cover" onClick={() => show(w.id)}>
                          {w.name}
                        </button>
                      </h3>
                      <p className="meta" title={fullTime(w.updatedAt)}>
                        {updated(w.updatedAt)}
                      </p>
                    </div>
                    {w.favorite && <Icon name="star-filled" size={16} />}
                  </div>
                  <div className="row gap-s">
                    <Stack session={w} />
                    {w.archived ? (
                      <button type="button" className="button small" aria-label={t("Restore {name}", { name: w.name })} onClick={() => restore(w.id)}>
                        {t("Restore")}
                      </button>
                    ) : (
                      <button type="button" className="button small" aria-label={t("Resume {name}", { name: w.name })} onClick={() => resume(w.id)}>
                        {t("Resume")}
                      </button>
                    )}
                  </div>
                </div>
              </li>
            ))}
          </ul>
        </section>
      )}
      {all && !error && !found.length && (
        <div className="done">
          <Fox pose="tidur" width={240} />
          <p>{t(text ? "No sessions match your search." : empty)}</p>
          {!text && filter === "sessions" && (
            <button type="button" className="button primary" onClick={() => go({ page: "editor" })}>
              {t("Save session")}
            </button>
          )}
        </div>
      )}
    </div>
  );
}

function Stack({ session }: { session: api.WorkspaceSummary }) {
  const total = Object.values(session.counts).reduce((sum, n) => sum + n, 0);
  const rest = total - session.icons.length;
  return (
    <span className="grow stack-icons" role="img" aria-label={describeCounts(session.counts)} title={describeCounts(session.counts)}>
      {session.icons.map((icon) => (
        <img key={icon} src={icon} alt="" draggable={false} />
      ))}
      {rest > 0 && <span className="meta">+{rest}</span>}
    </span>
  );
}
