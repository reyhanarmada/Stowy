import type { Item, OpenItem } from "../api";
import { t } from "../i18n";
import { Icon } from "./Icon";

const ICON = { file: "document", folder: "folder", project: "code", app: "app", tab: "tab" };

export function ItemText({ item }: { item: Item & Partial<OpenItem> }) {
  const place = item.kind === "app" ? t("App only") : item.folder;
  return (
    <>
      {item.icon ? <img className="item-icon" src={item.icon} alt="" draggable={false} /> : <Icon name={ICON[item.kind]} size={28} />}
      <span className="grow label">
        <p className="name">{item.label}</p>
        <p className="meta" title={item.folder || undefined}>
          {item.app && item.kind !== "app" && item.kind !== "tab" ? `${item.app} · ${place}` : place}
        </p>
        {item.guess && <p className="meta guess">{t("Check the location before saving")}</p>}
        {item.cleaned && (
          <p className="meta guess">{t("An access code was removed from this address. The page may ask you to sign in again.")}</p>
        )}
      </span>
    </>
  );
}
