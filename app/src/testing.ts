import type { Item, WorkspaceDetail, WorkspaceSummary } from "./api";

export const summary = (id: string, name: string, more: Partial<WorkspaceSummary> = {}): WorkspaceSummary => ({
  id,
  name,
  note: "Lanjutkan diagram",
  icon: "briefcase",
  favorite: false,
  archived: false,
  revision: 1,
  updatedAt: 0,
  counts: { file: 2, folder: 1, project: 0, app: 0, tab: 0 },
  banner: 0,
  icons: [],
  ...more,
});

export const item = (id: string, label = `${id}.docx`): Item => ({ id, kind: "file", label, folder: "D:\\Kuliah" });

export const detail = (id: string, name: string, items: Item[]): WorkspaceDetail => ({ ...summary(id, name), items });

// jsdom belum mendukung dialog modal.
const openers = new WeakMap<HTMLDialogElement, Element | null>();
HTMLDialogElement.prototype.showModal = function () {
  openers.set(this, document.activeElement);
  this.open = true;
  this.querySelector("button")?.focus();
};
// Seperti browser: fokus hanya kembali bila dialog ditutup selagi masih di halaman.
HTMLDialogElement.prototype.close = function () {
  this.open = false;
  if (this.isConnected) (openers.get(this) as HTMLElement | null)?.focus();
};
