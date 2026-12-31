import { type ReactNode, useLayoutEffect, useRef } from "react";

type Props = { title: string; onCancel: () => void; children: ReactNode; wide?: boolean };

/** Dialog bawaan browser: fokus terkurung dan kembali ke pemicu. Tombol pertama mendapat fokus, jadi taruh jalur aman di depan. */
export function Dialog({ open, ...props }: Props & { open: boolean }) {
  return open ? <Modal {...props} /> : null;
}

function Modal({ title, onCancel, children, wide }: Props) {
  const ref = useRef<HTMLDialogElement>(null);
  // Harus ditutup sebelum elemennya dilepas dari halaman, kalau tidak fokus hilang.
  useLayoutEffect(() => {
    const dialog = ref.current;
    dialog?.showModal();
    return () => dialog?.close();
  }, []);
  return (
    <dialog
      ref={ref}
      className={wide ? "wide" : undefined}
      aria-label={title}
      onCancel={(e) => {
        e.preventDefault();
        onCancel();
      }}
    >
      <h2>{title}</h2>
      {children}
    </dialog>
  );
}
