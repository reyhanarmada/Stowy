import { useEffect, useRef, useState } from "react";
import * as api from "../api";
import { t, type Text } from "../i18n";
import { shrink, toBlob } from "../image";
import { Banner, BANNERS } from "./Banner";
import { Dialog } from "./Dialog";
import { SessionIcon } from "./SessionIcon";

const ICONS: [api.IconKey, Text][] = [
  ["briefcase", "Briefcase"],
  ["backpack", "Backpack"],
  ["folder", "Folder"],
];

/** `banner` kosong berarti sesi baru yang mendapat giliran banner berikutnya. */
export type Appearance = { icon: api.IconKey; image?: string | null; banner?: number };
type Props = { value: Appearance; onCancel: () => void; onSave: (value: Appearance) => void };

export function Customize({ value, onCancel, onSave }: Props) {
  const [draft, setDraft] = useState(value);
  const [failed, setFailed] = useState(false);
  const picker = useRef<HTMLInputElement>(null);

  const use = async (read: () => Blob) => {
    try {
      const image = await shrink(read());
      setDraft((d) => ({ ...d, image }));
      setFailed(false);
    } catch {
      setFailed(true);
    }
  };
  useEffect(() => {
    const stop = api.onImageDropped((url) => (url ? void use(() => toBlob(url)) : setFailed(true)));
    return () => void stop.then((f) => f());
  }, []);

  return (
    <Dialog open wide title={t("Change icon and banner")} onCancel={onCancel}>
      <div className="customize">
        <section className="stack-s">
          <h3>{t("Session icon")}</h3>
          <div className="drop">
            <SessionIcon icon={draft.icon} image={draft.image} size={64} />
            <div className="grow stack-s">
              <p>{t("Drop an image here, or choose one from your computer.")}</p>
              <div className="row wrap gap-s">
                <button type="button" className="button small" onClick={() => picker.current?.click()}>
                  {t("Upload image")}
                </button>
                <span className="note">PNG, JPG, WebP</span>
              </div>
              <input
                ref={picker}
                className="sr"
                type="file"
                tabIndex={-1}
                accept="image/png,image/jpeg,image/webp"
                aria-label={t("Upload image")}
                onChange={(e) => {
                  const file = e.target.files?.[0];
                  if (file) void use(() => file);
                  e.target.value = "";
                }}
              />
            </div>
          </div>
          {failed && (
            <p className="notice" role="alert">
              {t("This image couldn't be read. Try a PNG, JPG, or WebP file.")}
            </p>
          )}
          <div className="row gap-s" role="group" aria-label={t("Built-in icons")}>
            {ICONS.map(([icon, name]) => (
              <button
                key={icon}
                type="button"
                className="choice"
                aria-label={t(name)}
                title={t(name)}
                aria-pressed={!draft.image && draft.icon === icon}
                onClick={() => setDraft({ ...draft, icon, image: null })}
              >
                <SessionIcon icon={icon} />
              </button>
            ))}
          </div>
        </section>
        <section className="stack-s">
          <h3>{t("Banner")}</h3>
          <div className="banner-grid" role="group" aria-label={t("Banner")}>
            {BANNERS.map(({ file, name }, i) => (
              <button
                key={file}
                type="button"
                className="choice"
                aria-label={t(name)}
                title={t(name)}
                aria-pressed={draft.banner === i}
                onClick={() => setDraft({ ...draft, banner: i })}
              >
                <Banner banner={i} />
              </button>
            ))}
          </div>
        </section>
      </div>
      <div className="row wrap end">
        <button type="button" className="button" onClick={onCancel}>
          {t("Cancel")}
        </button>
        <button type="button" className="button primary" onClick={() => onSave(draft)}>
          {t("Save")}
        </button>
      </div>
    </Dialog>
  );
}
