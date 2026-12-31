const SIDE = 256;
const TYPES = ["image/png", "image/jpeg", "image/webp"];

/** Memotong gambar menjadi persegi kecil. Berkas aslinya tidak diubah dan tidak disimpan. */
export async function shrink(file: Blob): Promise<string> {
  if (!TYPES.includes(file.type)) throw new Error("jenis gambar tidak didukung");
  const picture = await createImageBitmap(file);
  const side = Math.min(picture.width, picture.height);
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = SIDE;
  const pen = canvas.getContext("2d")!;
  pen.imageSmoothingQuality = "high";
  pen.drawImage(picture, (picture.width - side) / 2, (picture.height - side) / 2, side, side, 0, 0, SIDE, SIDE);
  picture.close();
  return canvas.toDataURL("image/webp", 0.9);
}

export function toBlob(url: string): Blob {
  const [head, data] = url.split(",");
  return new Blob([Uint8Array.from(atob(data), (c) => c.charCodeAt(0))], { type: head.slice(5, head.indexOf(";")) });
}
