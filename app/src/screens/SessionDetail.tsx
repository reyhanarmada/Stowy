import { useCallback, useEffect, useState } from "react";
import * as api from "../api";
import { Banner } from "../components/Banner";
import { Customize } from "../components/Customize";
import { Dialog } from "../components/Dialog";
import { Icon } from "../components/Icon";
import { ItemText } from "../components/ItemText";
import { SessionIcon } from "../components/SessionIcon";
import { t } from "../i18n";
import { back, go } from "../nav";
import { codeOf, fullTime, message, resultMessage, updated } from "../text";

export function SessionDetail({ id }: { id: string }) {
  const [session, setSession] = useState<api.WorkspaceDetail>();
  const [error, setError] = useState("");
  const [deleting, setDeleting] = useState(false);
  const [customizing, setCustomizing] = useState(false);
  const [removing, setRemoving] = useState<api.Item>();
  const [opening, setOpening] = useState("");
  const [opened, setOpened] = useState<{ item: api.Item; result: api.ItemResult }>();

  const load = useCallback(async () => {
    try {
      setSession(await api.getWorkspace(id));
      setError("");
    } catch (e) {
      setError(codeOf(e) || "LOAD_FAILED");
    }
  }, [id]);
  useEffect(() => {
    void load();
    addEventListener("focus", load);
    return () => removeEventListener("focus", load);
  }, [load]);

  const act = async (work: Promise<unknown>) => {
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

  const removeItem = (from: api.WorkspaceDetail, item: api.Item) =>
    api.commitWorkspace({
      operationId: crypto.randomUUID(),
      workspaceId: from.id,
      baseRevision: from.revision,
      name: from.name,
      note: from.note,
      icon: from.icon,
      keepItemIds: from.items.filter((i) => i.id !== item.id).map((i) => i.id),
      candidateIds: [],
    });

  const remove = async () => {
    setDeleting(false);
    try {
      await api.deleteWorkspace(id);
      back();
    } catch (e) {
      setError(codeOf(e) || "ACTION_FAILED");
    }
  };

  const favorite = session?.favorite ? t("Remove from favorites") : t("Add to favorites");
  return (
    <div className="scroll">
      <header className="page-head">
        <button type="button" className="back" title={t("Back (Alt + left arrow)")} onClick={back}>
          <Icon name="arrow_left" size={16} />
          {t("Back")}
        </button>
        <span className="grow" />
        {session && !session.archived && (
          <>
            <button type="button" className="button small" onClick={() => go({ page: "editor", workspace: id })}>
              <Icon name="edit" size={16} />
              {t("Edit")}
            </button>
            <button
              type="button"
              className="icon-button"
              aria-pressed={session.favorite}
              aria-label={favorite}
              title={favorite}
              onClick={() => act(api.setFavorite(id, !session.favorite))}
            >
              <Icon name={session.favorite ? "star-filled" : "star"} />
            </button>
            <button type="button" className="icon-button" aria-label={t("Move to archive")} title={t("Move to archive")} onClick={() => act(api.setArchived(id, true))}>
              <Icon name="archive" />
            </button>
          </>
        )}
        {session && (
          <button type="button" className="icon-button" aria-label={t("Delete from Stowy")} title={t("Delete from Stowy")} onClick={() => setDeleting(true)}>
            <Icon name="delete" />
          </button>
        )}
      </header>
      {error && (
        <div className="notice danger" role="alert">
          <Icon name="error_circle" />
          <span className="grow">{message(error)}</span>
        </div>
      )}
      {session && (
        <>
          <Banner banner={session.banner} className="hero">
            <div className="hero-text with-icon">
              <button type="button" className="icon-edit" aria-label={t("Change icon and banner")} title={t("Change icon and banner")} onClick={() => setCustomizing(true)}>
                <SessionIcon icon={session.icon} image={session.image} size={64} />
                <span className="badge">
                  <Icon name="edit" size={14} />
                </span>
              </button>
              <div className="stack-s">
                <h1 className="clamp">{session.name}</h1>
                {session.note && <p className="clamp">{session.note}</p>}
                <p className="small" title={fullTime(session.updatedAt)}>
                  {updated(session.updatedAt)}
                </p>
                <div>
                  {session.archived ? (
                    <button type="button" className="button on-banner" onClick={() => act(api.setArchived(id, false))}>
                      {t("Restore")}
                    </button>
                  ) : (
                    <button
                      type="button"
                      className="button on-banner"
                      onClick={() => go({ page: "result", workspace: id, operation: crypto.randomUUID() })}
                    >
                      {t("Resume all")}
                    </button>
                  )}
                </div>
              </div>
            </div>
          </Banner>
          {opened && session.items.some((i) => i.id === opened.item.id) && (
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
            {session.items.map((item) => (
              <li className="item" key={item.id}>
                <ItemText item={item} />
                {!session.archived && (
                  <>
                    <button
                      type="button"
                      className="button small"
                      aria-label={t("Open {name}", { name: item.label })}
                      disabled={!!opening}
                      onClick={() => openItem(session, item)}
                    >
                      {opening === item.id ? t("Opening…") : t("Open")}
                    </button>
                    <button
                      type="button"
                      className="icon-button plain"
                      aria-label={t("Remove {name} from session", { name: item.label })}
                      title={session.items.length > 1 ? t("Remove from session") : t("A session needs at least one item")}
                      disabled={session.items.length < 2}
                      onClick={() => setRemoving(item)}
                    >
                      <Icon name="delete" />
                    </button>
                  </>
                )}
              </li>
            ))}
          </ul>
        </>
      )}
      {customizing && session && (
        <Customize
          value={session}
          onCancel={() => setCustomizing(false)}
          onSave={({ icon, image, banner }) => {
            setCustomizing(false);
            void act(api.customizeWorkspace(id, icon, { image, banner }));
          }}
        />
      )}
      <Dialog
        open={!!removing}
        title={t("Remove {name} from {session}?", { name: removing?.label ?? "", session: session?.name ?? "" })}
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
              void act(removeItem(session!, removing!));
            }}
          >
            {t("Remove")}
          </button>
        </div>
      </Dialog>
      <Dialog open={deleting} title={t("Delete {name} from Stowy?", { name: session?.name ?? "" })} onCancel={() => setDeleting(false)}>
        <p>{t("Its list and note are deleted permanently. Your original files aren't deleted.")}</p>
        <div className="row wrap">
          <button className="button" onClick={() => setDeleting(false)}>
            {t("Cancel")}
          </button>
          <button className="button danger" onClick={remove}>
            {t("Delete")}
          </button>
        </div>
      </Dialog>
    </div>
  );
}
