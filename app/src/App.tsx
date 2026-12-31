import { type ReactNode, useCallback, useEffect, useRef, useState } from "react";
import * as api from "./api";
import { Sidebar } from "./components/Sidebar";
import { leave, mayLeave, type Route, setHandlers } from "./nav";
import { BrowserTabs } from "./screens/BrowserTabs";
import { Editor } from "./screens/Editor";
import { Feedback } from "./screens/Feedback";
import { ResumeResult } from "./screens/ResumeResult";
import { SessionDetail } from "./screens/SessionDetail";
import { Sessions } from "./screens/Sessions";
import { Settings } from "./screens/Settings";

type Entry = Route & { n: number; over?: boolean };
const HOME: Entry = { page: "sessions", n: 0 };

const draw = (at: Entry, shown: boolean): ReactNode => {
  switch (at.page) {
    case "detail":
      return <SessionDetail id={at.workspace ?? ""} />;
    case "editor":
      return <Editor workspaceId={at.workspace} shown={shown} />;
    case "result":
      return <ResumeResult workspaceId={at.workspace ?? ""} operationId={at.operation ?? ""} />;
    case "browser":
      return <BrowserTabs over={at.over} />;
    case "settings":
      return <Settings />;
    case "feedback":
      return <Feedback />;
    default:
      return <Sessions filter={at.page} />;
  }
};

export function App({ start }: { start: Route }) {
  const [stack, setStack] = useState<Entry[]>([{ ...start, n: 1 }]);
  const latest = useRef(stack);
  latest.current = stack;
  const count = useRef(1);

  const put = useCallback((next: Entry[]) => {
    latest.current = next;
    setStack(next);
  }, []);
  const uncover = useCallback(() => {
    if (latest.current.at(-1)?.over) put(latest.current.slice(0, -1));
  }, [put]);
  const go = useCallback(
    (route: Route, over = false) => {
      const push = () => put([...latest.current.slice(-20), { ...route, over, n: ++count.current }]);
      if (over) return push();
      // Pertanyaan soal draf ada di layar yang tertutup, jadi perlihatkan dulu.
      uncover();
      leave(push);
    },
    [put, uncover],
  );
  const back = useCallback(() => {
    if (latest.current.at(-1)?.over) return uncover();
    leave(() => put(latest.current.length > 1 ? latest.current.slice(0, -1) : [HOME]));
  }, [put, uncover]);

  useEffect(() => {
    setHandlers({ go, back });
    const asked = api.onNavigate(go);
    const closing = api.onCloseRequest(() => {
      uncover();
      return mayLeave(() => void api.closeWindow());
    });
    const press = (event: KeyboardEvent) => {
      if (event.altKey && event.key === "ArrowLeft" && !document.querySelector("dialog[open]")) {
        event.preventDefault();
        back();
      }
    };
    addEventListener("keydown", press);
    return () => {
      removeEventListener("keydown", press);
      void asked.then((stop) => stop());
      void closing.then((stop) => stop());
    };
  }, [go, back, uncover]);

  const current = stack.at(-1)!;
  const mounted = current.over ? stack.slice(-2) : [current];
  const from = current.page === "detail" ? stack.findLast((e) => ["sessions", "favorites", "archive"].includes(e.page)) : undefined;
  return (
    <div className="shell">
      <Sidebar page={from?.page ?? current.page} />
      <main className="stage">
        <div className="drag" data-tauri-drag-region />
        {mounted.map((entry) => (
          <div key={entry.n} className="page" hidden={entry !== current}>
            {draw(entry, entry === current)}
          </div>
        ))}
      </main>
    </div>
  );
}
