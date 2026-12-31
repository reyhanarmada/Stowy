const files = import.meta.glob<string>("../../../assets/brand/pose/*.svg", { query: "?url", import: "default", eager: true });

export type Pose = "melambai" | "dokumen" | "tas" | "mencari" | "senang" | "tidur";

export function Fox({ pose, width }: { pose: Pose; width: number }) {
  return <img className="fox" src={files[`../../../assets/brand/pose/${pose}.svg`]} width={width} alt="" aria-hidden="true" />;
}
