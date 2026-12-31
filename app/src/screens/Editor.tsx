import { type ReactNode, useCallback, useEffect, useRef, useState } from "react";
import * as api from "../api";
import { Dialog } from "../components/Dialog";
import { Fox } from "../components/Fox";
import { Icon } from "../components/Icon";
import { ItemText } from "../components/ItemText";
import { type Appearance, Customize } from "../components/Customize";
import { SessionIcon } from "../components/SessionIcon";
import { plural, t, type Text } from "../i18n";
import { back, go, goOver, setGuard } from "../nav";
import { codeOf, message } from "../text";

type Draft = Appearance & {
  name: string;
  note: string;
  /** ID item tersimpan yang dikeluarkan pengguna. */
  removed: string[];
  added: (api.Item & { checked: boolean })[];
};

const EMPTY: Draft = { name: "", note: "", icon: "briefcase", removed: [], added: [] };
const place = (i: api.Item) =>
  i.address ?? `${i.kind === "project"}|${i.kind === "app"}|${i.folder}|${i.label}`.toLowerCase();
const windowOf = (i: api.OpenItem) => t("{app} tabs, window {n}", { app: i.app, n: i.window ?? "" });

export function Editor({ workspaceId, shown = true }: { workspaceId?: string; shown?: boolean }) {
  const [base, setBase] = useState<api.WorkspaceDetail>();
  const [draft, setDraft] = useState(EMPTY);
  const [clean, setClean] = useState(EMPTY);
  const [open, setOpen] = useState<api.OpenItem[]>([]);
  const [scan, setScan] = useState<"busy" | "done" | "incomplete" | "failed">("busy");
  const [linked, setLinked] = useState(true);
  const [rejected, setRejected] = useState<api.Picked["rejected"]>([]);
  const [error, setError] = useState<api.CommandError>();
  const [newer, setNewer] = useState<string[]>();
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState<api.Saved>();
  const [asking, setAsking] = useState<() => void>();
  const [customizing, setCustomizing] = useState(false);
  const operation = useRef(crypto.randomUUID() as string);
  const busy = useRef(false);
  const nameField = useRef<HTMLInputElement>(null);

  // Isi yang berbeda adalah operasi yang berbeda. Isi yang sama memakai ID yang sama, supaya tidak tersimpan dua kali.
  const change = (next: Partial<Draft>) => {
    operation.current = crypto.randomUUID();
    setDraft((d) => ({ ...d, ...next }));
  };

  const load = useCallback(() => {
    if (!workspaceId) return nameField.current?.focus();
    setError(undefined);
    api.getWorkspace(workspaceId).then(
      (w) => {
        const loaded = { ...EMPTY, name: w.name, note: w.note, icon: w.icon, image: w.image, banner: w.banner };
        setBase(w);
        setDraft(loaded);
        setClean(loaded);
      },
      (e) => setError(e),
    );
  }, [workspaceId]);
  useEffect(load, [load]);

  const latestScan = useRef(0);
  const look = useCallback(() => {
    const mine = ++latestScan.current;
    const finish = (state: typeof scan, items?: api.OpenItem[]) => {
      if (mine !== latestScan.current) return;
      if (items) setOpen(items);
      setScan(state);
    };
    setScan("busy");
    api.scanOpen().then(
      (found) => {
        finish(found.incomplete ? "incomplete" : "done", found.items);
        setLinked(found.linked);
      },
      () => finish("failed"),
    );
  }, []);
  // Browser bisa baru terhubung selagi layar ini tertutup layar lain.
  useEffect(() => {
    if (shown) look();
  }, [look, shown]);

  const dirty = !saved && JSON.stringify(draft) !== JSON.stringify(clean);
  useEffect(() => {
    setGuard((proceed) => {
      if (dirty) setAsking(() => proceed);
      return !dirty;
    });
    void api.setEditing(dirty);
    return () => setGuard();
  }, [dirty]);
  useEffect(() => () => void api.setEditing(false), []);

  const old = base?.items ?? [];
  const kept = old.filter((i) => !draft.removed.includes(i.id));
  const chosen = draft.added.filter((i) => i.checked);
  const total = kept.length + chosen.length;
  // Yang sudah tersimpan tidak ditawarkan lagi. Pilihan yang tidak lagi terbuka tetap tampil di bawah.
  const offered = open.filter((o) => !old.some((i) => place(i) === place(o)));
  const extra = draft.added.filter((i) => !offered.some((o) => o.id === i.id));
  const extraChosen = extra.filter((i) => i.checked).length;
  const apps = offered.filter((i) => i.kind !== "tab");
  const tabs = Map.groupBy(
    offered.filter((i) => i.kind === "tab"),
    windowOf,
  );
  const picked = (from: api.Item[]) => from.filter((i) => chosen.some((c) => c.id === i.id));
  /** Tab yang alamatnya dibersihkan harus dicentang sendiri, karena hasilnya bisa berbeda dari yang terbuka. */
  const toggleAll = (from: api.OpenItem[]) => {
    const all = from.filter((i) => !i.cleaned);
    const rest = draft.added.filter((a) => !from.some((i) => i.id === a.id));
    change({ added: picked(from).length ? rest : [...rest, ...all.map((i) => ({ ...i, checked: true }))] });
  };
  const rows = (items: api.OpenItem[]) =>
    items.map((i) => (
      <li key={i.id}>
        <label className="item">
          <input type="checkbox" checked={chosen.some((c) => c.id === i.id)} onChange={() => toggle(i)} />
          <ItemText item={i} />
        </label>
      </li>
    ));
  const toggle = (item: api.OpenItem) =>
    change({
      added: chosen.some((i) => i.id === item.id)
        ? draft.added.filter((i) => i.id !== item.id)
        : [...draft.added.filter((i) => i.id !== item.id), { ...item, checked: true }],
    });

  const pick = async (kind: api.ItemKind) => {
    try {
      const picked = await api.pickItems(kind);
      setRejected(picked.rejected);
      const again = old.filter((i) => picked.added.some((p) => place(p) === place(i))).map((i) => i.id);
      const fresh = picked.added.filter((p) => !old.some((i) => place(i) === place(p)));
      if (!picked.added.length) return;
      change({
        removed: draft.removed.filter((id) => !again.includes(id)),
        added: [
          ...draft.added.map((i) => (fresh.some((p) => p.id === i.id) ? { ...i, checked: true } : i)),
          ...fresh.filter((p) => !draft.added.some((i) => i.id === p.id)).map((p) => ({ ...p, checked: true })),
        ],
      });
    } catch (e) {
      setError({ code: codeOf(e) });
    }
  };

  const save = async () => {
    if (busy.current) return;
    busy.current = true;
    setSaving(true);
    setError(undefined);
    try {
      const { name, note, icon, image, banner } = draft;
      setSaved(
        await api.commitWorkspace({
          operationId: operation.current,
          ...(base && { workspaceId: base.id, baseRevision: base.revision }),
          name,
          note,
          icon,
          keepItemIds: kept.map((i) => i.id),
          candidateIds: chosen.map((i) => i.id),
          ...((image !== clean.image || banner !== clean.banner) && { look: { image, banner } }),
        }),
      );
    } catch (e) {
      setError(e as api.CommandError);
    } finally {
      busy.current = false;
      setSaving(false);
    }
  };

  /** Muat revisi terbaru tanpa membuang ketikan pengguna. */
  const review = useCallback(async () => {
    if (!base) return;
    try {
      const latest = await api.getWorkspace(base.id);
      const take = (key: "name" | "note") => (draft[key] === base[key] ? latest[key] : draft[key]);
      const differs = (key: "name" | "note", text: Text) =>
        draft[key] !== base[key] && latest[key] !== base[key] && latest[key] !== draft[key]
          ? [t(text, { value: latest[key] || t("empty") })]
          : [];
      const count = (n: number, one: Text, many: Text) => (n ? [plural(n, one, many)] : []);
      const missing = (from: api.Item[], other: api.Item[]) => from.filter((i) => !other.some((o) => o.id === i.id)).length;
      setNewer([
        ...differs("name", "Name in the latest version: {value}"),
        ...differs("note", "Note in the latest version: {value}"),
        ...count(missing(latest.items, base.items), "{n} item added in the latest version.", "{n} items added in the latest version."),
        ...count(missing(base.items, latest.items), "{n} item removed in the latest version.", "{n} items removed in the latest version."),
      ]);
      operation.current = crypto.randomUUID();
      setDraft({ ...draft, name: take("name"), note: take("note"), icon: draft.icon === base.icon ? latest.icon : draft.icon });
      setClean({ ...EMPTY, name: latest.name, note: latest.note, icon: latest.icon, image: clean.image, banner: clean.banner });
      setBase(latest);
      setError(undefined);
    } catch (e) {
      setError(e as api.CommandError);
    }
  }, [base, draft, clean]);

  if (saved)
    return (
      <div className="window">
        <div className="body done" role="status">
          <Fox pose="tas" width={220} />
          <h2>{plural(saved.itemCount, "{n} item saved. All your windows are still open.", "{n} items saved. All your windows are still open.")}</h2>
          <p className="note">{t("Stowy saved the locations. Save any document changes in their own apps.")}</p>
        </div>
        <footer className="foot">
          <button className="button primary" autoFocus onClick={() => go({ page: "detail", workspace: saved.id })}>
            {t("View session")}
          </button>
        </footer>
      </div>
    );

  const code = error?.code;
  // Formulir kosong yang disimpan sebelum datanya termuat akan membuat ruang kerja baru.
  if (workspaceId && !base)
    return (
      <div className="window">
        <div className="body">
          {code && (
            <div className="notice danger" role="alert">
              <span className="grow">{message(code)}</span>
              <button className="button small" onClick={load}>
                {t("Try again")}
              </button>
            </div>
          )}
        </div>
      </div>
    );

  return (
    <form
      className="window"
      onSubmit={(e) => {
        e.preventDefault();
        void save();
      }}
    >
      <header className="page-head">
        {workspaceId && (
          <button type="button" className="back" onClick={back}>
            <Icon name="arrow_left" size={16} />
            {t("Back")}
          </button>
        )}
        <h1>{workspaceId ? t("Edit session") : t("Save session")}</h1>
      </header>
      <div className="body editor">
        <div className="editor-about stack-m">
          <div className="row">
            <SessionIcon icon={draft.icon} image={draft.image} size={64} />
            <button type="button" className="button small" onClick={() => setCustomizing(true)}>
              {t("Change icon and banner")}
            </button>
          </div>
          <label className="stack">
            {t("Name")}
            <input
              ref={nameField}
              className="field"
              placeholder={t("For example, Thesis or Client work")}
              value={draft.name}
              aria-invalid={code?.startsWith("NAME") || undefined}
              onChange={(e) => change({ name: e.target.value })}
            />
          </label>
          <label className="stack">
            {t("Note")}
            <textarea
              className="field"
              placeholder={t("Where do you want to pick up?")}
              value={draft.note}
              onChange={(e) => change({ note: e.target.value })}
            />
          </label>
          <p className="note">{t("Stowy saves locations. Your original files aren't moved or copied.")}</p>
        </div>
        <div className="editor-items stack-m">
        <Group
          title={t("Open now")}
          count={t("{n} of {total} selected", { n: picked(apps).length, total: apps.length })}
          action={
            <button type="button" className="button small" onClick={look} disabled={scan === "busy"}>
              {t("Scan again")}
            </button>
          }
          note={
            scan === "busy" && !open.length
              ? t("Looking for what's open…")
              : scan === "failed"
                ? t("The list of apps couldn't be read. Scan again or add files below.")
                : scan === "incomplete"
                  ? t("Some apps haven't responded. Scan again to complete the list.")
                  : !offered.length
                    ? t("No other apps are open.")
                    : apps.some((i) => i.kind === "app")
                      ? t("“App only” means its contents aren't saved. Add the files below if you need them.")
                      : undefined
          }
        >
          {rows(apps)}
        </Group>
        {[...tabs].map(([title, list]) => (
          <Group
            key={title}
            title={title}
            count={t("{n} of {total} selected", { n: picked(list).length, total: list.length })}
            action={
              <button type="button" className="button small" onClick={() => toggleAll(list)} aria-label={t(picked(list).length ? "Clear selection: {title}" : "Select all: {title}", { title })}>
                {t(picked(list).length ? "Clear selection" : "Select all")}
              </button>
            }
          >
            {rows(list)}
          </Group>
        ))}
        {!linked && (
          <div className="row wrap">
            <p className="note grow">{t("Connect your browser to choose tabs one by one.")}</p>
            <button type="button" className="button small" onClick={() => goOver({ page: "browser" })}>
              {t("Connect browser")}
            </button>
          </div>
        )}
        <div className="row wrap gap-s">
          <Add icon="document" onClick={() => pick("file")}>
            {t("Add files")}
          </Add>
          <Add icon="folder" onClick={() => pick("folder")}>
            {t("Add folders")}
          </Add>
          <Add icon="code" onClick={() => pick("project")}>
            {t("Add VS Code project")}
          </Add>
        </div>
        {rejected.length > 0 && (
          <div className="notice" role="alert">
            <Icon name="warning" />
            <ul className="grow">
              {rejected.map((r, i) => (
                <li key={i}>
                  <strong>{r.label}</strong>: {message(r.code)}
                </li>
              ))}
            </ul>
          </div>
        )}
        {newer && (
          <div className="notice" role="status">
            <Icon name="warning" />
            <ul className="grow">
              <li>{t("The latest version is loaded. Check the list before saving.")}</li>
              {newer.map((line) => (
                <li key={line}>{line}</li>
              ))}
            </ul>
          </div>
        )}
        {base && (
          <Group title={t("Saved")} count={plural(kept.length, "{n} item", "{n} items")}>
            {old.map((i) => {
              const out = draft.removed.includes(i.id);
              return (
                <li key={i.id} className={out ? "item removed" : "item"}>
                  <ItemText item={i} />
                  <button
                    type="button"
                    className="icon-button plain"
                    title={out ? t("Undo removal") : t("Remove from list")}
                    aria-label={t(out ? "Undo removal of {name}" : "Remove {name} from list", { name: i.label })}
                    onClick={() =>
                      change({ removed: out ? draft.removed.filter((id) => id !== i.id) : [...draft.removed, i.id] })
                    }
                  >
                    <Icon name={out ? "arrow_undo" : "subtract_circle"} />
                  </button>
                </li>
              );
            })}
          </Group>
        )}
        {extra.length > 0 && (
          <Group title={base ? t("New") : t("Selection")} count={t("{n} selected", { n: extraChosen })}>
            {extra.map((i) => (
              <li key={i.id}>
                <label className="item">
                  <input
                    type="checkbox"
                    checked={i.checked}
                    onChange={() =>
                      change({ added: draft.added.map((o) => (o.id === i.id ? { ...o, checked: !o.checked } : o)) })
                    }
                  />
                  <ItemText item={i} />
                </label>
              </li>
            ))}
          </Group>
        )}
        </div>
      </div>
      <footer className="foot">
        {code && (
          <div className="notice danger grow" role="alert">
            <span className="grow">{message(code)}</span>
            {code === "NAME_TAKEN" && error?.detail && (
              <>
                <button type="button" className="button small" onClick={() => go({ page: "editor", workspace: error.detail! })}>
                  {t("Open")}
                </button>
                <button type="button" className="button small" onClick={() => nameField.current?.focus()}>
                  {t("Rename")}
                </button>
              </>
            )}
            {code === "E10" && (
              <button type="button" className="button small" onClick={review}>
                {t("Review changes")}
              </button>
            )}
          </div>
        )}
        <button type="button" className="button" onClick={back}>
          {t("Cancel")}
        </button>
        <button className="button primary" aria-busy={saving}>
          {workspaceId
            ? plural(total, "Update {n} item", "Update {n} items")
            : total
              ? plural(total, "Save {n} item", "Save {n} items")
              : t("Save")}
        </button>
      </footer>
      {customizing && (
        <Customize
          value={draft}
          onCancel={() => setCustomizing(false)}
          onSave={({ icon, image, banner }) => {
            setCustomizing(false);
            change({ icon, image, banner });
          }}
        />
      )}
      <Dialog open={!!asking} title={t("Discard these changes?")} onCancel={() => setAsking(undefined)}>
        <p>{t("This session hasn't been saved. Your original files aren't affected.")}</p>
        <div className="row wrap">
          <button type="button" className="button primary" onClick={() => setAsking(undefined)}>
            {t("Keep editing")}
          </button>
          <button type="button" className="button danger" onClick={asking}>
            {t("Discard draft")}
          </button>
        </div>
      </Dialog>
    </form>
  );
}

function Add({ icon, onClick, children }: { icon: string; onClick: () => void; children: ReactNode }) {
  return (
    <button type="button" className="button" onClick={onClick}>
      <Icon name={icon} />
      {children}
    </button>
  );
}

type GroupProps = { title: string; count: string; action?: ReactNode; note?: string; children: ReactNode[] };
function Group({ title, count, action, note, children }: GroupProps) {
  return (
    <section role="group" aria-label={title} className="stack-s">
      <div className="row">
        <h3 className="grow">{title}</h3>
        <span className="note" role="status">
          {count}
        </span>
        {action}
      </div>
      {children.length > 0 && <ul className="card list">{children}</ul>}
      {note && (
        <p className="note" role="status">
          {note}
        </p>
      )}
    </section>
  );
}
