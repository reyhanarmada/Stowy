# Hasil prototipe panel cepat

31 Desember 2026. Tauri 2.13.1, WebView2 159, Windows 11 (build 26300), i5-12450HX, RAM 12 GB, 1920 × 1080, tersambung listrik. Satu perangkat saja.

**Kesimpulan:** Tauri layak dilanjutkan. Sembunyikan panel dengan menidurkan WebView (`tidur`). Cara ini memenuhi target waktu dan memori sekaligus.

## Waktu muncul

Dari tekanan tombol shortcut sampai kolom pencarian fokus dan dua frame selesai. 50 kali per varian, 0 gagal. Target p95 ≤300 ms.

| Varian | Median | p95 | Maks |
|---|---:|---:|---:|
| hangat, kaca | 46 ms | 79 ms | 87 ms |
| hangat, solid | 56 ms | 114 ms | 130 ms |
| **tidur, kaca** | **73 ms** | **113 ms** | **115 ms** |
| tidur, solid | 83 ms | 104 ms | 107 ms |
| ulang, kaca | 642 ms | 728 ms | 1260 ms |
| ulang, solid | 685 ms | 930 ms | 1072 ms |

- Setelah tidur 7 detik (8 sampel), maksimum 111 ms. Setelah tidur 50 detik (2 sampel), maksimum 103 ms.
- Aplikasi dibuka dari nol dengan profil yang sudah ada: median 741 ms, maksimum 829 ms (5 sampel).
- Kaca dan solid tidak menunjukkan selisih yang konsisten.

## Memori dan CPU saat panel tersembunyi

Private working set host dan semua proses WebView. Target rata-rata ≤80 MiB dan CPU <0,5%.

| Varian (kaca) | Setelah 20 detik | Setelah 2 menit | Memori komit | CPU setelah 2 menit |
|---|---:|---:|---:|---:|
| hangat | 92 MiB | 47 MiB (36–92) | 152 MiB | 0,13% |
| **tidur** | **8 MiB** | **15 MiB (12–17)** | 147 MiB | 0,00% |
| ulang | 4 MiB | 2 MiB | 5 MiB | 0,00% |

Working set rendah pada `tidur` terjadi karena Windows mengeluarkan memori yang tidak dipakai dari RAM aktif. Memori komitnya tetap sekitar 150 MiB, jadi jangan mengklaim bahwa Stowy hanya memakai 15 MiB.

Mode `hangat` tidak stabil: satu putaran lain setelah 2 menit rata-rata 80 MiB dengan rentang 59–95.

## Temuan lain

1. **`Ctrl+Alt+Space` sudah dipakai aplikasi lain di perangkat uji.** Pendaftaran gagal dengan galat 1409. Prototipe kini tetap hidup di tray. Pengukuran memakai `Ctrl+Alt+F12`.
2. **Sudut jendela kaca ditentukan Windows.** Acrylic native mengikuti sudut jendela Windows, sehingga radius 24 di design.md tidak tercapai.
3. **Jendela solid tampak putih sebelum halaman termuat.** Tampilkan jendela setelah halaman siap.

## Batas

- Periode diam 2 menit dengan sampel 1 menit, lebih pendek dari metode FRD (sampel 10 menit).
- Kemunculan pertama setelah tidur berjam-jam atau saat RAM penuh belum diuji.
- Data contoh statis dan huruf Segoe. Belum ada SQLite, Schibsted Grotesk, atau penyambung Chrome.
- Belum diuji di perangkat kelas bawah atau saat memakai baterai.

## Mengulang

Perlu Rust dan Visual Studio Build Tools (C++). Dari folder `prototipe`:

```powershell
cd panel; cargo build --release; cd ..
powershell -ExecutionPolicy Bypass -File ukur.ps1 latensi
powershell -ExecutionPolicy Bypass -File ukur.ps1 dingin -Hanya tidur
powershell -ExecutionPolicy Bypass -File ukur.ps1 memori -Tenang 120 -Sampel 12
```

Pada `latensi` dan `dingin`, panel muncul sendiri dan merebut fokus keyboard. Jangan mengetik selama pengukuran.
