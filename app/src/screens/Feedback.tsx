import { useState } from "react";
import * as api from "../api";
import { Banner } from "../components/Banner";
import { t, type Text } from "../i18n";
import { codeOf, message } from "../text";

const KINDS: { kind: "bug" | "idea"; banner: number; title: Text; about: Text }[] = [
  { kind: "bug", banner: 6, title: "Report a bug", about: "Something didn't open, looked wrong, or stopped working." },
  { kind: "idea", banner: 1, title: "Suggest an idea", about: "Something you wish Stowy could do, or do better." },
];
const STEPS: [Text, Text][] = [
  ["A GitHub form opens in your browser", "You need a free GitHub account. Your Stowy and Windows versions are already filled in."],
  ["Say what happened", "Write what you did and what you expected. A screenshot helps."],
  ["Send it", "Anyone can read reports, so leave out private names and file names."],
];

export function Feedback() {
  const [error, setError] = useState("");
  const open = (kind: "bug" | "idea") => {
    setError("");
    api.openFeedback(kind).catch((e) => setError(message(codeOf(e))));
  };
  return (
    <div className="scroll">
      <header className="page-head">
        <h1>{t("Feedback")}</h1>
      </header>
      {error && (
        <div className="notice" role="alert">
          <span className="grow">{error}</span>
        </div>
      )}
      <div className="cards two">
        {KINDS.map(({ kind, banner, title, about }) => (
          <section key={kind} className="session-card">
            <Banner banner={banner} />
            <div className="session-body">
              <p className="grow">{t(about)}</p>
              <div>
                <button type="button" className="button primary" onClick={() => open(kind)}>
                  {t(title)}
                </button>
              </div>
            </div>
          </section>
        ))}
      </div>
      <section className="stack-s">
        <h3>{t("What happens next")}</h3>
        <ol className="card next">
          {STEPS.map(([title, about]) => (
            <li key={title}>
              <strong>{t(title)}</strong>
              <p className="note">{t(about)}</p>
            </li>
          ))}
        </ol>
      </section>
    </div>
  );
}
