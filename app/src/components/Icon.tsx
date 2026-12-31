const files = import.meta.glob<string>("../icons/*.svg", { query: "?raw", import: "default", eager: true });

/** Ikon Fluent dari berkas lokal. Selalu dekoratif, jadi labelnya ditulis di tombol. */
export function Icon({ name, size = 20 }: { name: string; size?: number }) {
  const svg = files[`../icons/${name}.svg`];
  return (
    <span className="icon" aria-hidden="true" style={{ width: size, height: size }} dangerouslySetInnerHTML={{ __html: svg }} />
  );
}
