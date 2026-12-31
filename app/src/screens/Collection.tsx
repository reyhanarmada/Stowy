import { useCallback, useEffect, useState } from "react";
import * as api from "../api";
import { Dialog } from "../components/Dialog";
import { Fox } from "../components/Fox";
import { Icon } from "../components/Icon";
import { ItemText } from "../components/ItemText";
import { t, type Text } from "../i18n";
import { codeOf, describeCounts, fullTime, message, resultMessage, updated } from "../text";

const FILTERS = {
  All: (w: api.WorkspaceSummary) => !w.archived,
  Favorites: (w: api.WorkspaceSummary) => !w.archived && w.favorite,
  Archive: (w: api.WorkspaceSummary) => w.archived,
};
type Filter = keyof typeof FILTERS;

const EMPTY: Record<Filter, Text> = {
  All: "No workspaces yet. Choose files or folders you want to open again.",
  Favorites: "No favorites yet.",
  Archive: "Your archive is empty.",
};

export function Collection() {
  const [all, setAll] = useState<api.WorkspaceSummary[]>();
  const [filter, setFilter] = useState<Filter>("All");
  const [query, setQuery] = useState("");
  const [chosen, setChosen] = useState("");
  const [detail, setDetail] = useState<api.WorkspaceDetail>();
  const [error, setError] = useState("");
  const [deleting, setDeleting] = useState<api.WorkspaceSummary>();

  const [removing, setRemoving] = useState<{ from: api.WorkspaceDetail; item: api.Item }>();
  const [opening, setOpening] = useState("");
  const [opened, setOpened] = useState<{ item: api.Item; result: api.ItemResult }>();

  const load = useCallback(async () => {
    try {
      setAll(await api.listWorkspaces());
      setError("");
    } catch (e) {
      setError(codeOf(e) || "LOAD_FAILED");
    }
  }, []);

  // Jendela lain bisa mengubah data, jadi segarkan saat jendela ini aktif lagi.
  useEffect(() => {
    void load();
    addEventListener("focus", load);
    return () => removeEventListener("focus", load);
  }, [load]);

  const text = query.trim().toLowerCase();
  const shown = (all ?? [])
    .filter(FILTERS[filter])
    .filter((w) => `${w.name}\n${w.note}`.toLowerCase().includes(text))
    .sort((a, b) => Number(b.favorite) - Number(a.favorite) || b.updatedAt - a.updatedAt);
  const current = chosen ? shown.find((w) => w.id === chosen) : shown[0];

  // Kunci pilihan awal, supaya tombol tidak diam-diam berpindah ke ruang kerja lain saat daftar disegarkan.
  useEffect(() => {
    if (!chosen && current) setChosen(current.id);
  }, [chosen, current]);

  useEffect(() => {
    if (!current) return setDetail(undefined);
    let stale = false;
    api.getWorkspace(current.id).then(
      (d) => !stale && setDetail(d),
      (e) => !stale && setError(codeOf(e)),
    );
    return () => {
      stale = true;
    };
  }, [current?.id, current?.revision]); // eslint-disable-line

  const act = async (work: Promise<void>) => {
    try {
      await work;
      await load();
    } catch (e) {
      setError(codeOf(e) || "ACTION_FAILED");
    }
  };

  const openItem = async (w: api.WorkspaceDetail, item: api.Item) => {
    setOpening(item.id);
    setOpened(undefined);
    setError("");
    try {
      const [result] = await api.resume({
        operationId: crypto.randomUUID(),
        workspaceId: w.id,
        revision: w.revision,
        itemIds: [item.id],
      });
      setOpened({ item, result });
    } catch (e) {
      setError(codeOf(e) || "RESUME_FAILED");
    } finally {
      setOpening("");
    }
  };

  const removeItem = async ({ from, item }: { from: api.WorkspaceDetail; item: api.Item }) => {
    await api.commitWorkspace({
      operationId: crypto.randomUUID(),
      workspaceId: from.id,
      baseRevision: from.revision,
      name: from.name,
      note: from.note,
      icon: from.icon,
      keepItemIds: from.items.filter((i) => i.id !== item.id).map((i) => i.id),
      candidateIds: [],
    });
  };

  return (
    <div className="collection">
      <nav className="side" aria-label={t("Collection")}>
        <div className="search">
          <Icon name="search" />
          <input
            className="field"
            aria-label={t("Search your collection")}
            placeholder={t("Search names or notes")}
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              setChosen("");
            }}
          />
        </div>
        <div className="row gap-s" role="group" aria-label={t("Filter")}>
          {(Object.keys(FILTERS) as Filter[]).map((name) => (
            <button key={name} className="chip" aria-pressed={filter === name} onClick={() => {
                setFilter(name);
                setChosen("");
              }}>
              {t(name)}
            </button>
          ))}
        </div>
        <ul className="side-list" aria-label={t("Workspace list")}>
          {shown.map((w) => (
            <li key={w.id}>
              <button className="side-row" aria-current={w.id === current?.id || undefined} onClick={() => setChosen(w.id)}>
                <span className="bag">
                  <Icon name={`${w.icon}-filled`} size={24} />
                </span>
                <span className="grow">
                  <span className="row gap-s">
                    <span className="name">{w.name}</span>
                    {w.favorite && <Icon name="star-filled" size={14} />}
                  </span>
                  <span className="meta block">{describeCounts(w.counts)}</span>
                </span>
              </button>
            </li>
          ))}
        </ul>
        <button className="button" onClick={() => api.openWindow("editor")}>
          <Icon name="add" />
          {t("Save session")}
        </button>
      </nav>
      <main className="body stack-m">
        {error && (
          <div className="notice danger" role="alert">
            <Icon name="error_circle" />
            <span className="grow">{message(error)}</span>
          </div>
        )}
        {current && detail?.id === current.id && (
          <>
            <section className="hero gradient">
              <div className="grow stack-s">
                <h1>{detail.name}</h1>
                <p className="note" title={fullTime(current.updatedAt)}>
                  {updated(current.updatedAt)}
                </p>
                {detail.note && <p className="hero-note">{detail.note}</p>}
                <div>
                  {current.archived ? (
                    <button className="button" onClick={() => act(api.setArchived(current.id, false))}>
                      {t("Restore")}
                    </button>
                  ) : (
                    <button className="button" onClick={() => api.openWindow("result", current.id, crypto.randomUUID())}>
                      {t("Resume")}
                    </button>
                  )}
                </div>
              </div>
              <Fox pose={current.archived ? "tidur" : "tas"} width={210} />
            </section>
            {opened && detail.items.some((i) => i.id === opened.item.id) && (
              <div className={opened.result.reason ? "notice" : "note"} role="status">
                {opened.result.reason ? (
                  <>
                    <Icon name="warning" />
                    <span className="grow">
                      <strong>{opened.item.label}</strong>: {resultMessage(opened.item, opened.result)}
                    </span>
                  </>
                ) : (
                  t("Asked Windows to open {name}.", { name: opened.item.label })
                )}
              </div>
            )}
            <ul className="card list" aria-label={t("Items")}>
              {detail.items.map((item) => (
                <li className="item" key={item.id}>
                  <ItemText item={item} />
                  {!current.archived && (
                    <>
                      <button
                        className="button small"
                        aria-label={t("Open {name}", { name: item.label })}
                        disabled={!!opening}
                        onClick={() => openItem(detail, item)}
                      >
                        {opening === item.id ? t("Opening…") : t("Open")}
                      </button>
                      <button
                        className="icon-button plain"
                        aria-label={t("Remove {name} from session", { name: item.label })}
                        title={detail.items.length > 1 ? t("Remove from session") : t("A session needs at least one item")}
                        disabled={detail.items.length < 2}
                        onClick={() => setRemoving({ from: detail, item })}
                      >
                        <Icon name="delete" />
                      </button>
                    </>
                  )}
                </li>
              ))}
            </ul>
            <div className="row wrap gap-s">
              {!current.archived && (
                <>
                  <button className="button" onClick={() => api.openWindow("editor", current.id)}>
                    <Icon name="edit" />
                    {t("Update")}
                  </button>
                  <button
                    className="button"
                    aria-pressed={current.favorite}
                    onClick={() => act(api.setFavorite(current.id, !current.favorite))}
                  >
                    <Icon name={current.favorite ? "star-filled" : "star"} />
                    {current.favorite ? t("Remove from favorites") : t("Add to favorites")}
                  </button>
                  <button className="button" onClick={() => act(api.setArchived(current.id, true))}>
                    <Icon name="archive" />
                    {t("Move to archive")}
                  </button>
                </>
              )}
              <button className="button danger" onClick={() => setDeleting(current)}>
                <Icon name="delete" />
                {t("Delete from Stowy")}
              </button>
            </div>
          </>
        )}
        {!current && shown.length > 0 && <p className="note">{t("Choose a workspace from the list.")}</p>}
        {all && !error && !shown.length && (
          <div className="done">
            <Fox pose="tidur" width={240} />
            <p>{text ? t("No workspaces match your search.") : t(EMPTY[filter])}</p>
          </div>
        )}
      </main>
      <Dialog
        open={!!removing}
        title={t("Remove {name} from {workspace}?", { name: removing?.item.label ?? "", workspace: removing?.from.name ?? "" })}
        onCancel={() => setRemoving(undefined)}
      >
        <p>{t("Only its entry in this session is removed. The original file or app stays where it is.")}</p>
        <div className="row wrap">
          <button className="button" onClick={() => setRemoving(undefined)}>
            {t("Cancel")}
          </button>
          <button
            className="button danger"
            onClick={() => {
              setRemoving(undefined);
              void act(removeItem(removing!));
            }}
          >
            {t("Remove")}
          </button>
        </div>
      </Dialog>
      <Dialog open={!!deleting} title={t("Delete {name} from Stowy?", { name: deleting?.name ?? "" })} onCancel={() => setDeleting(undefined)}>
        <p>{t("Its list and note are deleted permanently. Your original files aren't deleted.")}</p>
        <div className="row wrap">
          <button className="button" onClick={() => setDeleting(undefined)}>
            {t("Cancel")}
          </button>
          <button
            className="button danger"
            onClick={() => {
              setDeleting(undefined);
              void act(api.deleteWorkspace(deleting!.id));
            }}
          >
            {t("Delete")}
          </button>
        </div>
      </Dialog>
    </div>
  );
}
