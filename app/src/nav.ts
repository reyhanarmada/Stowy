/** Perpindahan layar di jendela utama. App yang menggambar, layar lain hanya meminta. */
export type Page = "sessions" | "favorites" | "archive" | "detail" | "editor" | "result" | "browser" | "settings" | "feedback";
export type Route = { page: Page; workspace?: string; operation?: string };
/** `over` menampilkan layar di atas layar sekarang, supaya drafnya tetap ada saat kembali. */
type Handlers = { go: (route: Route, over?: boolean) => void; back: () => void };

let handlers: Handlers = { go: () => {}, back: () => {} };
export const setHandlers = (next: Handlers) => {
  handlers = next;
};
export const go = (route: Route) => handlers.go(route);
export const goOver = (route: Route) => handlers.go(route, true);
export const back = () => handlers.back();

/** false menahan perpindahan. `proceed` dijalankan nanti bila pengguna setuju membuang drafnya. */
type Guard = (proceed: () => void) => boolean;
let guard: Guard | undefined;
export const setGuard = (next?: Guard) => {
  guard = next;
};
export const mayLeave = (proceed: () => void) => !guard || guard(proceed);
export const leave = (proceed: () => void) => {
  if (mayLeave(proceed)) proceed();
};
