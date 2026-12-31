import type { IconKey } from "../api";
import { Icon } from "./Icon";

/** Gambar pilihan pengguna, atau ikon bawaan bila tidak ada. */
export function SessionIcon({ icon, image, size = 40 }: { icon: IconKey; image?: string | null; size?: number }) {
  const style = { width: size, height: size, borderRadius: size * 0.3 };
  if (image) return <img className="bag" src={image} alt="" style={style} draggable={false} />;
  return (
    <span className="bag" style={style}>
      <Icon name={`${icon}-filled`} size={size * 0.6} />
    </span>
  );
}
