import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Language } from "./i18n";
import type { Route } from "./nav";

export type ItemKind = "file" | "folder" | "project" | "app" | "tab";
export type IconKey = "briefcase" | "backpack" | "folder";
export type Outcome = "opened" | "alreadyOpen" | "requestSent" | "needsAction" | "skipped" | "failed";
export type ItemResult = { itemId: string; outcome: Outcome; reason: string | null };
export type Item = { id: string; kind: ItemKind; label: string; folder: string; address?: string | null; icon?: string | null };
/**
 * `app` nama aplikasinya. `guess` berarti lokasinya perlu diperiksa pengguna. `window` nomor jendela browser sebuah tab.
 * `cleaned` berarti bagian pribadi alamatnya dibuang.
 */
export type OpenItem = Item & { app: string; guess: boolean; window?: number | null; cleaned?: boolean };
/** `linked` berarti ada browser yang tersambung. */
export type Scan = { items: OpenItem[]; incomplete: boolean; linked: boolean };
export type Chrome = { enabled: boolean; outdated: boolean; browsers: string[]; folder: string };
export type WorkspaceSummary = {
  id: string;
  name: string;
  note: string;
  icon: IconKey;
  favorite: boolean;
  archived: boolean;
  revision: number;
  updatedAt: number;
  counts: Record<ItemKind, number>;
  /** Nomor gambar kepala sesi, lihat components/Banner.tsx. */
  banner: number;
  image?: string | null;
  icons: string[];
};
/** `banner` kosong berarti memakai gilirannya. */
export type Look = { banner?: number; image?: string | null };
export type WorkspaceDetail = WorkspaceSummary & { items: Item[] };
export type Interrupted = { operationId: string; workspaceId: string; results: ItemResult[] };
export type Picked = { added: Item[]; rejected: { label: string; code: string }[] };
export type Saved = { id: string; revision: number; itemCount: number };
export type CommandError = { code: string; detail?: string | null };
export type Theme = "system" | "light" | "dark";
export type Screen = "editor" | "sessions" | "settings" | "result";

export type CommitInput = {
  operationId: string;
  workspaceId?: string;
  baseRevision?: number;
  name: string;
  note: string;
  icon: IconKey;
  keepItemIds: string[];
  candidateIds: string[];
  look?: Look;
};
export type ResumeInput = { operationId: string; workspaceId: string; revision: number; itemIds?: string[] };
export type RelinkInput = {
  operationId: string;
  workspaceId: string;
  revision: number;
  itemId: string;
  candidateId: string;
};

export const search = (query: string) => invoke<WorkspaceSummary[]>("search", { query });
export const listWorkspaces = () => invoke<WorkspaceSummary[]>("list_workspaces");
export const getWorkspace = (id: string) => invoke<WorkspaceDetail>("get_workspace", { id });
export const pickItems = (kind: ItemKind) => invoke<Picked>("pick_items", { kind });
export const scanOpen = () => invoke<Scan>("scan_open");
export const commitWorkspace = (input: CommitInput) => invoke<Saved>("commit_workspace", { input });
export const resume = (input: ResumeInput) => invoke<ItemResult[]>("resume", { input });
export const cancelResume = (operationId: string) => invoke<void>("cancel_resume", { operationId });
export const relink = (input: RelinkInput) => invoke<Saved>("relink", { input });
export const setFavorite = (id: string, on: boolean) => invoke<void>("set_favorite", { id, on });
export const setArchived = (id: string, on: boolean) => invoke<void>("set_archived", { id, on });
export const customizeWorkspace = (id: string, icon: IconKey, look: Look) => invoke<void>("customize_workspace", { id, icon, look });
/** Keluar dan pembaruan menunggu selama ada draf yang belum disimpan. */
export const setEditing = (on: boolean) => invoke<void>("set_editing", { on });
export const deleteWorkspace = (id: string) => invoke<void>("delete_workspace", { id });
export const getInterrupted = () => invoke<Interrupted[]>("get_interrupted");
export const getShortcut = () => invoke<{ value: string | null; registered: boolean }>("get_shortcut");
export const setShortcut = (value: string | null) => invoke<void>("set_shortcut", { value });
export const getLanguage = () => invoke<Language>("get_language");
export const setLanguage = (value: Language) => invoke<void>("set_language", { value });
export const getTheme = () => invoke<Theme>("get_theme");
export const setTheme = (value: Theme) => invoke<void>("set_theme", { value });
export const getChrome = () => invoke<Chrome>("get_chrome");
export const setChrome = (on: boolean) => invoke<void>("set_chrome", { on });
export const getAppInfo = () => invoke<{ version: string; windows: string }>("get_app_info");
export const openFeedback = (kind: "bug" | "idea") => invoke<void>("open_feedback", { kind });
/** Bila berhasil, Stowy menutup dirinya dan terbuka lagi dalam versi baru, jadi tidak ada jawaban. */
export const installUpdate = (version: string) => invoke<void>("install_update", { version });
export const openReleases = () => invoke<void>("open_releases");
export const openWindow = (screen: Screen, workspaceId?: string, operationId?: string) =>
  invoke<void>("open_window", { screen, workspaceId, operationId });
export const hidePanel = () => invoke<void>("hide_panel");
export const pageReady = () => invoke<void>("page_ready");

/** Terkirim ke semua jendela, supaya bahasanya berganti tanpa dimuat ulang. */
export const onLanguage = (handle: (language: Language) => void) => listen<Language>("language", (event) => handle(event.payload));

type Asked = { screen: Screen; workspace?: string | null; operation?: string | null };
export const routeOf = ({ screen, workspace, operation }: Asked): Route => ({
  page: screen,
  workspace: workspace ?? undefined,
  operation: operation ?? undefined,
});
/** Panel cepat dan menu tray meminta jendela utama berpindah layar. */
export const onNavigate = (handle: (route: Route) => void) => listen<Asked>("navigate", (event) => handle(routeOf(event.payload)));

/** Gambar yang diseret ke jendela, atau null bila berkasnya bukan gambar yang didukung. */
export const onImageDropped = (handle: (url: string | null) => void) => listen<string | null>("image-dropped", (event) => handle(event.payload));

export const onResumeProgress = (handle: (progress: { operationId: string; result: ItemResult }) => void) =>
  listen<{ operationId: string; result: ItemResult }>("resume-progress", (event) => handle(event.payload));

export const minimizeWindow = () => getCurrentWindow().minimize();
export const toggleMaximize = () => getCurrentWindow().toggleMaximize();
/** Meminta tutup, jadi draf yang belum disimpan masih bisa menahannya. */
export const requestClose = () => getCurrentWindow().close();
/** Langsung menutup. */
export const closeWindow = () => getCurrentWindow().destroy();

/** `mayClose` dipanggil saat pengguna menutup jendela. false menahannya tetap terbuka. */
export const onCloseRequest = (mayClose: () => boolean) =>
  getCurrentWindow().onCloseRequested((event) => {
    if (!mayClose()) event.preventDefault();
  });
