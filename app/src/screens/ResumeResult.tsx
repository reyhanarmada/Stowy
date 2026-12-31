import { type ReactNode, useCallback, useEffect, useRef, useState } from "react";
import * as api from "../api";
import { Dialog } from "../components/Dialog";
import { Banner } from "../components/Banner";
import { Icon } from "../components/Icon";
import { ItemText } from "../components/ItemText";
import { plural, t, type Text } from "../i18n";
import { back } from "../nav";
import { codeOf, message, resultMessage } from "../text";

type Results = Record<string, api.ItemResult>;
type Replacement = { item: api.Item; found: api.Item };

const SENT: api.Outcome[] = ["requestSent", "opened", "alreadyOpen"];
const toRecord = (list: api.ItemResult[]): Results => Object.fromEntries(list.map((r) => [r.itemId, r]));

export function ResumeResult({ workspaceId, operationId }: { workspaceId: string; operationId: string }) {
  const [workspace, setWorkspace] = useState<api.WorkspaceDetail>();
  const [results, setResults] = useState<Results>({});
  const [running, setRunning] = useState(true);
  const [interrupted, setInterrupted] = useState(false);
  const [cancelled, setCancelled] = useState(false);
  const [dismissed, setDismissed] = useState<string[]>([]);
  const [error, setError] = useState("");
  const [replacement, setReplacement] = useState<Replacement>();
  const [confirming, setConfirming] = useState<string[]>();
  const operation = useRef(operationId);

  // Ruang kerja bisa diubah di jendela lain. Muat revisi terbaru supaya percobaan berikutnya bisa berhasil.
  const refresh = (id: string) => api.getWorkspace(id).then(setWorkspace, () => {});

  const start = useCallback(async (op: string, w: api.WorkspaceDetail, itemIds?: string[]) => {
    operation.current = op;
    setRunning(true);
    setInterrupted(false);
    setCancelled(false);
    setError("");
    let before: Results = {};
    if (itemIds)
      setResults((all) => {
        before = all;
        return Object.fromEntries(Object.entries(all).filter(([id]) => !itemIds.includes(id)));
      });
    try {
      const done = await api.resume({ operationId: op, workspaceId: w.id, revision: w.revision, ...(itemIds && { itemIds }) });
      setResults((all) => ({ ...all, ...toRecord(done) }));
      // Host hanya mengembalikan hasil sebagian untuk operasi lama yang terputus.
      setInterrupted(done.length < (itemIds ?? w.items).length);
    } catch (e) {
      setError(codeOf(e) || "RESUME_FAILED");
      setResults((all) => ({ ...before, ...all }));
      if (codeOf(e) === "E10") await refresh(w.id);
    } finally {
      setRunning(false);
    }
  }, []);

  useEffect(() => {
    // Dengarkan dulu, baru mulai, supaya tidak ada hasil yang terlewat.
    const stop = api.onResumeProgress(({ operationId: op, result }) => {
      if (op === operation.current) setResults((all) => ({ ...all, [result.itemId]: result }));
    });
    void Promise.all([api.getWorkspace(workspaceId), stop]).then(
      ([w]) => {
        setWorkspace(w);
        void start(operationId, w);
      },
      (e) => {
        setError(codeOf(e) || "RESUME_FAILED");
        setRunning(false);
      },
    );
    return () => void stop.then((f) => f());
  }, [workspaceId, operationId, start]);

  if (!workspace)
    return (
      <div className="window">
        <div className="body">{error && <Problem>{message(error)}</Problem>}</div>
      </div>
    );

  const items = workspace.items;
  const checked = items.filter((i) => results[i.id]).length;
  const sent = items.filter((i) => SENT.includes(results[i.id]?.outcome)).length;
  const unfinished = items.filter((i) => !SENT.includes(results[i.id]?.outcome) && !dismissed.includes(i.id)).map((i) => i.id);
  // Hanya browser yang bisa memastikan tabnya terbuka. Aplikasi lain sekadar menerima permintaan.
  const asked = items.some((i) => results[i.id]?.outcome === "requestSent") || !sent;
  const count = (one: Text, many: Text) => plural(items.length, one, many, { done: running ? checked : sent });
  const title = running
    ? count("{done} of {n} item checked", "{done} of {n} items checked")
    : sent === items.length
      ? asked
        ? count("{n} request sent", "{n} requests sent")
        : count("{n} item opened", "{n} items opened")
      : asked
        ? count("{done} of {n} request sent", "{done} of {n} requests sent")
        : count("{done} of {n} item opened", "{done} of {n} items opened");
  const problems = items.filter((i) => results[i.id]?.reason && !dismissed.includes(i.id));

  const retry = (ids: string[], sure = false) => {
    // Item tanpa hasil pasti mungkin sudah terbuka.
    if (!sure && ids.some((id) => !results[id] || results[id].reason === "E09")) return setConfirming(ids);
    setConfirming(undefined);
    void start(crypto.randomUUID(), workspace, ids);
  };

  const locate = async (item: api.Item) => {
    try {
      const { added, rejected } = await api.pickItems(item.kind);
      setError(added.length ? "" : (rejected[0]?.code ?? ""));
      if (added.length) setReplacement({ item, found: added[0] });
    } catch (e) {
      setError(codeOf(e) || "PICK_FAILED");
    }
  };

  const replace = async ({ item, found }: Replacement) => {
    setReplacement(undefined);
    try {
      await api.relink({
        operationId: crypto.randomUUID(),
        workspaceId,
        revision: workspace.revision,
        itemId: item.id,
        candidateId: found.id,
      });
      const latest = await api.getWorkspace(workspaceId);
      setWorkspace(latest);
      await start(crypto.randomUUID(), latest, [item.id]);
    } catch (e) {
      setError(codeOf(e) || "RELINK_FAILED");
      if (codeOf(e) === "E10") await refresh(workspaceId);
    }
  };

  return (
    <div className="window">
      <header className="page-head">
        <button type="button" className="back" onClick={back}>
          <Icon name="arrow_left" size={16} />
          {t("Back")}
        </button>
      </header>
      <div className="body stack-m">
        <Banner banner={workspace.banner} className="hero">
          <div className="hero-text">
            <p className="name">{workspace.name}</p>
            <h1 aria-live="polite">{title}</h1>
          </div>
        </Banner>
        {workspace.note && (
          <section className="card note-card">
            <h2 className="sr">{t("Note")}</h2>
            <p>{workspace.note}</p>
          </section>
        )}
        {error && <Problem>{message(error)}</Problem>}
        {!running && interrupted && <Problem>{t("The last run was interrupted. Stowy hasn't reopened anything.")}</Problem>}
        {!running && cancelled && <Problem>{t("Stopped. Items that were already opened stay open.")}</Problem>}
        {!running &&
          problems.map((item) => {
            const { reason } = results[item.id];
            return (
              <Problem key={item.id}>
                <strong>{item.label}</strong>
                <br />
                <span>{resultMessage(item, results[item.id])}</span>
                <div className="row wrap gap-s actions">
                  {reason === "E09" || item.kind === "app" || item.kind === "tab" ? (
                    <button className="button small" onClick={() => retry([item.id])} aria-label={t("Try {name} again", { name: item.label })}>
                      {t("Try again")}
                    </button>
                  ) : (
                    <button className="button small" onClick={() => locate(item)} aria-label={t("Find {name}", { name: item.label })}>
                      {item.kind === "file" ? t("Find file") : t("Find folder")}
                    </button>
                  )}
                  <button
                    className="button small"
                    onClick={() => setDismissed([...dismissed, item.id])}
                    aria-label={t("Skip {name}", { name: item.label })}
                  >
                    {t("Skip")}
                  </button>
                </div>
              </Problem>
            );
          })}
        <ul className="card list" aria-label={t("Items")}>
          {items.map((item) => (
            <li className="item" key={item.id}>
              <ItemText item={item} />
              <Status result={results[item.id]} running={running} dismissed={dismissed.includes(item.id)} />
            </li>
          ))}
        </ul>
        {!running && items.some((i) => results[i.id]?.outcome === "requestSent") && (
          <p className="note">{t("Stowy can't confirm that files are actually showing. Check their windows if something is missing.")}</p>
        )}
      </div>
      <footer className="foot">
        {running ? (
          <button
            className="button"
            onClick={() => {
              setCancelled(true);
              void api.cancelResume(operation.current);
            }}
          >
            {t("Stop")}
          </button>
        ) : (
          <>
            {unfinished.length > 0 && (
              <button className="button" onClick={() => retry(unfinished)}>
                {plural(unfinished.length, "Try {n} item again", "Try {n} items again")}
              </button>
            )}
            <button className="button primary" autoFocus onClick={() => api.closeWindow()}>
              {t("Back to work")}
            </button>
          </>
        )}
      </footer>
      <Dialog open={!!replacement} title={t("Change this item's location?")} onCancel={() => setReplacement(undefined)}>
        <p>{t("This session will use the new location.")}</p>
        <dl className="places">
          <dt>{t("Old location")}</dt>
          <dd>
            {replacement?.item.label}
            <span className="note">{replacement?.item.folder}</span>
          </dd>
          <dt>{t("New location")}</dt>
          <dd>
            {replacement?.found.label}
            <span className="note">{replacement?.found.folder}</span>
          </dd>
        </dl>
        <div className="row wrap">
          <button className="button" onClick={() => setReplacement(undefined)}>
            {t("Cancel")}
          </button>
          <button className="button primary" onClick={() => replace(replacement!)}>
            {t("Change location")}
          </button>
        </div>
      </Dialog>
      <Dialog open={!!confirming} title={t("Try opening again?")} onCancel={() => setConfirming(undefined)}>
        <p>{t("Check your windows before trying again. Items that did open could open twice.")}</p>
        <div className="row wrap">
          <button className="button" onClick={() => setConfirming(undefined)}>
            {t("Back")}
          </button>
          <button className="button primary" onClick={() => retry(confirming!, true)}>
            {t("Try anyway")}
          </button>
        </div>
      </Dialog>
    </div>
  );
}

function Problem({ children }: { children: ReactNode }) {
  return (
    <div className="notice" role="alert">
      <Icon name="warning" />
      <div className="grow">{children}</div>
    </div>
  );
}

function Status({ result, running, dismissed }: { result?: api.ItemResult; running: boolean; dismissed: boolean }) {
  const [tone, icon, text] =
    dismissed || result?.outcome === "skipped"
      ? ["", "subtract_circle", t("Skipped")]
      : !result
        ? ["", "clock", running ? t("Waiting") : t("Not recorded")]
        : result.reason === "E09"
          ? ["problem", "warning", t("Not confirmed")]
          : result.outcome === "failed"
            ? ["problem", "warning", t("Failed")]
            : result.outcome === "needsAction"
              ? ["problem", "warning", t("Needs action")]
              : result.outcome === "requestSent"
                ? ["sent", "send", t("Request sent")]
                : ["sent", "checkmark_circle", result.outcome === "alreadyOpen" ? t("Already open") : t("Opened")];
  return (
    <span className={`status ${tone}`}>
      <Icon name={icon} size={16} />
      {text}
    </span>
  );
}
