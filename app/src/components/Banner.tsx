import type { ReactNode } from "react";
import type { Text } from "../i18n";

const files = import.meta.glob<string>("../../../assets/brand/banner/*.svg", { query: "?url", import: "default", eager: true });

/** Urutannya tersimpan bersama sesi, jadi jangan diubah. Warna dasarnya mengisi tepi bila jendelanya lebar. */
export const BANNERS: { file: string; name: Text; base: string; dark?: boolean }[] = [
  { file: "01-melambai", name: "Waving", base: "#8fd0ff" },
  { file: "02-mengintip", name: "Peeking", base: "#ffd84a" },
  { file: "03-tidur", name: "Sleeping", base: "#16236b", dark: true },
  { file: "04-musik", name: "Listening to music", base: "#0e6b66", dark: true },
  { file: "05-membaca", name: "Reading", base: "#cfc6ff" },
  { file: "06-kopi", name: "Coffee break", base: "#9fe3c1" },
  { file: "07-mencari", name: "Searching", base: "#ddf1ff" },
  { file: "08-pesta", name: "Celebrating", base: "#3a2ba8", dark: true },
  { file: "09-merapikan", name: "Tidying up", base: "#2b57e8", dark: true },
  { file: "10-hujan", name: "Rainy day", base: "#7f9bd1" },
];

export function Banner({ banner, className = "", children }: { banner: number; className?: string; children?: ReactNode }) {
  const { file, base, dark } = BANNERS[banner] ?? BANNERS[0];
  return (
    <div className={`banner ${dark ? "on-dark" : "on-light"} ${className}`} style={{ backgroundColor: base }}>
      <img src={files[`../../../assets/brand/banner/${file}.svg`]} alt="" aria-hidden="true" draggable={false} />
      {children}
    </div>
  );
}
