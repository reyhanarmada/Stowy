# Hasil uji alpha 0.1.0-alpha.1

31 Desember 2026. Windows 11 (build 26300), i5-12450HX, RAM 12 GB, 1920 × 1080, satu perangkat. File contoh sintetis.

## Performa

| Pengujian | Hasil | Target | Status |
|---|---|---|---|
| Panel muncul, 50 kali | median 85 ms, p95 110 ms, maks 113 ms | p95 ≤300 ms | Lulus |
| Memori panel tertutup | rata-rata 10,4 MiB (4,8–19,8), 7 proses | rata-rata ≤80 MiB | Lulus |
| CPU panel tertutup | 0,003% | <0,5% | Lulus |
| Simpan 50 item, 30 kali | median 32 ms, p95 47 ms | p95 ≤500 ms | Lulus |
| Cari di 100 ruang kerja × 50 item, 50 kueri | median 131 ms, p95 167 ms | p95 ≤200 ms | Lulus, jarak ke batas tipis |

Memori dan CPU: tenang 2 menit, lalu 387 sampel selama 10 menit. Waktu muncul diukur satu build sebelum perbaikan akhir, yang tidak mengubah kode panel. Angka memori adalah private working set. Memori yang dipesan sekitar 157 MiB, jadi jangan memakai angka ini untuk promosi.

## Alur

| Uji | Hasil |
|---|---|
| 1. Simpan, nyalakan ulang, lanjutkan | Lulus dengan mematikan paksa proses Stowy, 5 item. **Nyalakan ulang Windows dengan 8 item belum diuji.** |
| 2. File dipindah, perbaiki lokasi, coba lagi | Lulus. Hanya item yang diperbaiki yang dikirim lagi. |
| 3. Perbarui | Perbarui tanpa kehilangan item lulus. Penambahan item lulus di tes otomatis, belum dicoba di aplikasi. |
| 4. Proses mati saat melanjutkan | Lulus. Muncul “Sesi sebelumnya terputus” dan tidak ada file yang terbuka sendiri. |
| 5. Hapus ruang kerja | Lulus. Semua file asli tetap ada. Ruang kerja lain tetap ada (tes otomatis). |
| 6. Aksesibilitas | Pilih dan lanjutkan dengan keyboard lulus. Tata letak pada ruang sempit setara skala 200% diperiksa lewat simulasi. **Narrator dan alur penuh hanya dengan keyboard belum diuji.** |

Database dan berkas pendampingnya tidak memuat nama ruang kerja, nama file, lokasi, atau catatan dalam bentuk terbaca. Aplikasi tidak menulis log.

## Temuan yang sudah diperbaiki

- Membuka folder `Laporan` menjalankan `Laporan.bat` di sebelahnya, karena Windows menambahkan ekstensi program. Sekarang folder dibuka dengan garis miring di akhir, dan file tanpa ekstensi tidak dikirim ke Windows.
- Membuka jendela baru dari panel dapat mengunci aplikasi.
- Meninjau proses yang terputus lebih dari seminggu lalu dapat membuka semua file lagi.
- Dialog hapus dapat berpindah ke ruang kerja lain saat daftar disegarkan.
- Panel menutup diri sesaat setelah dibuka.
- Daftar Koleksi hilang pada jendela sempit.

## Diketahui, belum diperbaiki

1. Kegagalan sementara membuka database baru pulih setelah Stowy dibuka ulang.
2. Bila disk penuh saat melanjutkan, ruang kerja bisa tetap terkunci sampai Stowy dibuka ulang. **Diperbaiki di alpha.7.**
3. Memilih ratusan file sekaligus bisa lambat.
4. Bila VS Code tidak ditemukan, saran yang muncul keliru (“Cari folder”).
5. Bila ruang kerja gagal dimuat di editor Perbarui, menyimpan akan membuat ruang kerja baru. **Diperbaiki di alpha.7.**
6. Mengulang Perbarui setelah galat simpan bisa menampilkan pesan konflik, walau datanya aman.
7. Mengganti lokasi ke file yang sudah ada di ruang kerja menghasilkan dua item yang sama.
8. Disk yang tidak merespons bisa menahan satu antrean, dan Hentikan tidak melepasnya.
9. Panel tidak memberi pesan bila jendela hasil gagal dibuka.
10. “Proses dihentikan” bisa muncul walau semua item sudah terkirim.
11. Simpan sesi bisa menampilkan layar sukses lama bila jendelanya dibiarkan terbuka.
12. Perekam shortcut menerima Ctrl+C atau Ctrl+V, yang akan mengganggu salin dan tempel. **Diperbaiki di alpha.7.**
13. Isian otomatis WebView belum dimatikan. Belum ditemukan data yang tersimpan olehnya.
14. Sebagian teks installer masih berbahasa Inggris, karena Tauri belum punya terjemahan Indonesia.

## Mengulang

Dari folder `app`, setelah `npm run tauri build`:

```powershell
node uji/ukur.mjs latensi 50
node uji/ukur.mjs memori 120 600
cargo test -p stowy-core --release --test performance -- --ignored --nocapture --test-threads=1
cargo test -p stowy-app -- --ignored
```

Perintah terakhir membuka satu jendela Explorer.

# Hasil uji alpha 0.1.0-alpha.2

31 Desember 2026, perangkat yang sama. Tes otomatis lulus: 54 inti, 33 aplikasi, 57 tampilan. Angka performa di atas belum diukur ulang.

| Uji | Hasil |
|---|---|
| Daftar **Sedang terbuka** | 8 baris muncul dalam sekitar 0,9 detik, tidak ada yang tercentang. Pindai ulang 0,12 detik dan pilihan bertahan. |
| Simpan Notepad, dokumen Word, dan proyek VS Code | 3 item tersimpan |
| Tutup Notepad, lalu lanjutkan | Notepad terbuka lagi. Permintaan untuk dokumen Word terkirim, jendelanya memang masih terbuka. |
| Proyek VS Code | Permintaan terkirim saat pembukanya diuji langsung. Di uji alur penuh gagal karena `LOCALAPPDATA` dialihkan ke folder uji, sedangkan VS Code terpasang di sana. |
| Aplikasi yang sudah dicopot | Dilaporkan tidak bisa dibuka (tes otomatis dengan ID yang tidak ada) |

Batas yang diketahui:

1. Notepad tersimpan sebagai **Hanya aplikasinya**, walau file di dalamnya sudah disimpan. Windows tidak menyebut lokasinya.
2. Tab browser tidak ikut tersimpan.
3. Aplikasi yang hanya ada di tray tidak muncul di daftar.
4. Membuka lagi aplikasi yang masih berjalan bisa membuat jendela kedua.
5. Aplikasi yang baru dipasang saat Stowy berjalan disimpan lewat lokasi programnya, jadi bisa berhenti bekerja setelah aplikasi itu diperbarui.
6. Photoshop, Blender, pembaca PDF, Excel, dan aplikasi yang berjalan sebagai administrator belum diuji.
7. Alpha.1 tidak bisa membaca ruang kerja yang memuat item aplikasi, jadi jangan kembali ke versi lama.

# Hasil uji alpha 0.1.0-alpha.3

31 Desember 2026, perangkat yang sama. Tes otomatis lulus: 35 aplikasi, 62 tampilan. Kode inti tidak berubah.

| Uji | Hasil |
|---|---|
| Buka satu item | Notepad terbuka, statusnya tampil di Koleksi tanpa jendela hasil |
| Hapus satu item | Item lain dan catatan tetap ada. Tombol hapus item terakhir mati. |
| Tema | Koleksi langsung berganti, jendela yang baru dibuka ikut tema yang dipilih |
| Tombol jendela | Tutup, kecilkan, besarkan, dan klik dua kali pada bilah judul berfungsi. **Menggeser jendela dengan mouse belum diuji.** |

**Notepad gagal dibuka di alpha.2.** Catatan Windows menunjukkan aktivasi pukul 13.27.39 ditolak dengan “The group or resource is not in the correct state”, lalu berhasil 38 detik kemudian. Penyebabnya di Windows belum diketahui dan kegagalannya tidak bisa diulang. Sekarang Stowy mencoba sampai tiga kali dalam sekitar 4 detik, dan pesannya tidak lagi menyebut aplikasinya dicopot. Percobaan ulang ini baru dibuktikan lewat tes otomatis.

# Hasil uji alpha 0.1.0-alpha.4

31 Desember 2026, perangkat yang sama. Tes otomatis lulus: 59 inti, 41 aplikasi, 71 tampilan.

Diuji dengan Google Chrome 159 dan Helium 159 yang asli, memakai profil sementara dan halaman lokal.

| Uji | Hasil |
|---|---|
| Hubungkan browser | Tersambung sendiri setelah ekstensi dimuat |
| Daftar tab | 5 tab dari 2 jendela, terkelompok per jendela. Halaman bawaan browser tidak ditampilkan. |
| Alamat berisi `token` | Nilainya dibuang sebelum sampai ke tampilan, dan barisnya diberi peringatan |
| Lanjutkan saat tab masih terbuka | Dilaporkan **Sudah terbuka**, tidak dibuka dua kali |
| Lanjutkan setelah semua tab ditutup | Kelimanya terbuka lagi, 3 di satu jendela dan 2 di jendela lain |
| Stowy dimulai ulang | Browser tersambung lagi sendiri |
| Putuskan | Pendaftaran penghubung terhapus |

Batas yang diketahui:

1. Melanjutkan saat browser belum berjalan belum diuji dengan browser asli.
2. Pemasangan ekstensi lewat **Load unpacked** berhasil di Helium milik pengguna. Di Chrome baru diuji lewat jalur pengembang.
3. Isian formulir, posisi gulir, grup tab, dan tab yang disematkan tidak ikut kembali.
4. Tab dengan alamat sama di satu profil digabung menjadi satu.
5. Kode pasangan, peninjauan alamat (S03a), dan pilihan saat beberapa tab cocok (S06a) belum ada.
6. Penyaring alamat mengenali nama parameter yang umum, jadi tidak menjamin semua rahasia terdeteksi.
7. Alpha.3 dan versi sebelumnya tidak bisa membaca ruang kerja yang memuat tab, jadi jangan kembali ke versi lama.

# Hasil uji alpha 0.1.0-alpha.5

31 Desember 2026, perangkat yang sama. Tes otomatis lulus: 59 inti, 41 aplikasi, 73 tampilan.

Tombol **Kembali** diuji di aplikasi asli: Pengaturan ke panel, Pengaturan ke Simpan sesi, Simpan sesi ke Koleksi, dan Koleksi ke panel.

# Hasil uji alpha 0.1.0-alpha.6

31 Desember 2026, perangkat yang sama. Tes otomatis lulus: 59 inti, 40 aplikasi, 72 tampilan. Perubahannya hanya tujuan tombol masukan dan berkas lisensi di installer.

# Hasil uji alpha 0.1.0-alpha.7

31 Desember 2026, perangkat yang sama. Tes otomatis lulus: 60 inti, 40 aplikasi, 77 tampilan.

| Perbaikan | Bukti |
|---|---|
| Shortcut umum seperti `Ctrl+C`, `Ctrl+V`, dan `Alt+F4` ditolak | Tes otomatis dan perekam di aplikasi asli |
| Perbarui tidak bisa menyimpan sebelum ruang kerjanya termuat | Tes otomatis dan aplikasi asli dengan ruang kerja yang tidak ada |
| Ruang kerja tidak terkunci bila catatan selesai gagal ditulis | Tes otomatis yang meniru galat tulis. Disk yang benar-benar penuh belum dicoba. |

Bila catatan selesai gagal ditulis, Stowy bisa menampilkan “Sesi sebelumnya terputus” saat dibuka lagi, walau prosesnya sudah selesai.

# Hasil uji alpha 0.1.0-alpha.8

31 Desember 2026, perangkat yang sama. Tes otomatis lulus: 60 inti, 42 aplikasi, 83 tampilan.

Bahasa awal menjadi Inggris, dengan Indonesia sebagai pilihan di Pengaturan. Diuji di aplikasi asli:

| Uji | Hasil |
|---|---|
| Ganti ke Indonesia saat beberapa jendela terbuka | Isi dan judul semua jendela berganti tanpa dimuat ulang |
| Panel cepat yang sedang tidur | Tampil dalam bahasa baru saat dibuka lagi |
| Draf di Simpan sesi | Tetap ada setelah bahasa berganti |
| Mulai ulang Stowy | Pilihan bahasa bertahan |

Teks menu tray, dialog keluar, dan pemilih file belum diperiksa langsung di layar.

# Hasil uji alpha 0.1.0-alpha.9

31 Desember 2026, perangkat yang sama. Tes otomatis lulus: 60 inti, 43 aplikasi, 89 tampilan.

**Dilaporkan pengguna di alpha.8.** Setelah Windows dinyalakan ulang, tab gagal karena browser belum tersambung dalam 12 detik. Setelah dicoba lagi satu per satu, tiap tab terbuka di jendela sendiri.

Diuji dengan Helium asli, profil sementara, dan halaman lokal:

| Uji | Hasil |
|---|---|
| Lanjutkan 5 tab saat browser tertutup dan sengaja diperlambat | Semua terbuka setelah 22 detik, di satu jendela, tanpa sisa tab kosong |
| Buka 4 tab satu per satu | Semua masuk ke jendela tab yang masih terbuka |

Kejadian setelah Windows benar-benar dinyalakan ulang belum diulang dengan versi ini.

# Hasil uji alpha 0.1.0-alpha.10

31 Desember 2026, perangkat yang sama. Tes otomatis lulus: 60 inti, 43 aplikasi, 90 tampilan.

**Dilaporkan pengguna di alpha.9.** Helium membuka jendela kosong, lalu jendela kedua berisi tab. Salinan ekstensi yang dijalankan Helium tidak memuat perbaikan alpha.9.

Diuji dengan Helium asli dan profil sementara:

| Uji | Hasil |
|---|---|
| Berkas ekstensi diganti selagi browser berjalan, lalu Stowy dibuka | Ekstensi berganti ke versi baru dan tersambung sendiri |
| Folder ekstensi tetap versi lama | Dicoba sekali, lalu tetap tersambung |
| Developer mode mati | Browser menonaktifkan ekstensi. Petunjuk pemasangan sekarang menyebutnya |
| Lanjutkan 5 tab saat browser tertutup | Satu jendela, tanpa jendela kosong |

**Ikon tray kedua** setelah Quit berasal dari Lucent Obsidian, yang memasang tray sendiri. Dipastikan pengguna, bukan masalah Stowy.

# Hasil uji alpha 0.1.0-alpha.11

31 Desember 2026, perangkat yang sama. Tes otomatis lulus: 63 inti, 43 aplikasi, 90 tampilan.

**Dilaporkan pengguna di alpha.10.** Semua tab gagal dengan "Your browser isn't connected yet", karena ekstensinya dihapus lalu dipasang lagi dan mendapat profil baru.

| Uji di Helium asli, profil sementara | alpha.10 | alpha.11 |
|---|---|---|
| Hapus dan pasang lagi ekstensi, lalu lanjutkan sesi lama | Gagal setelah 45 detik | Terbuka dalam 0,1 detik, satu jendela |
| Lanjutkan 5 tab saat browser tertutup | Satu jendela | Satu jendela |

Batas: setelah dipasang ulang, layar Perbarui bisa menampilkan tab yang sudah tersimpan sebagai tab baru.

# Hasil uji alpha 0.1.0-alpha.12

31 Desember 2026, perangkat yang sama. Tes otomatis lulus: 63 inti, 45 aplikasi, 98 tampilan.

Diuji di aplikasi asli, dengan daftar rilis GitHub yang sebenarnya:

| Uji | Hasil |
|---|---|
| Pengaturan dibuka tanpa mengeklik tombol | Tidak ada permintaan ke internet |
| Periksa pembaruan | Satu permintaan ke daftar rilis Stowy, lalu "You have the latest version." |
| Alamat lain, termasuk repo lain di GitHub | Diblokir |
| Ada versi lebih baru (jawaban tiruan) | Pesan dan tombol halaman unduhan tampil, juga dalam bahasa Indonesia |

Perbarui sekarang diuji dengan dua versi uji, kunci uji, dan server lokal:

| Uji | Hasil |
|---|---|
| alpha.12 diperbarui ke alpha.13 | 4 dari 4 berhasil dan terbuka lagi, 8 sampai 12 detik |
| Installer diubah, nomor versi palsu, atau tanpa tanda tangan | Ditolak, versi lama tetap berjalan |
| Jendela simpan sedang terbuka | Ditunda tanpa mengunduh |

Sekali, versi uji gagal dimulai dengan galat WebView2 setelah proses uji sebelumnya dimatikan paksa. Galat itu tidak muncul lagi dalam lima kali start berikutnya, dan penyebab pastinya belum diketahui.

Belum dicoba: pembaruan lewat GitHub sungguhan, dan tombol halaman unduhan di aplikasi asli.

## 0.1.0-alpha.13 · dashboard satu jendela

Diuji di aplikasi asli dengan data tiruan dan Google Chrome berprofil sementara.

| Yang diuji | Hasil |
|---|---|
| Ikon asli untuk 6 aplikasi dan 1 folder yang sedang terbuka | Semua terisi, termasuk aplikasi Store |
| Logo situs untuk 5 tab dari 3 situs | Semua terisi dan berbeda per situs |
| Mengganti banner dan mengunggah gambar | Tersimpan tanpa menaikkan revisi |
| Salinan data dari alpha.12 | Kedua sesi terbaca, mendapat banner, dan ikonnya terisi |
| Ekstensi alpha.12 diganti alpha.13 di Helium, dengan Developer mode menyala | Memuat ulang sendiri, tetap aktif, dan tersambung |
| Tema terang dan gelap, lebar 1100 dan 640, bahasa Indonesia | Terbaca dan tidak terpotong |

Belum dicoba: menyeret gambar dan jendela dengan tetikus sungguhan, dan aplikasi tanpa ikon.

## 0.1.0-alpha.14 · hasil tab yang keliru

Dilaporkan pengguna: Google Scholar terbuka, tetapi Stowy menulis "Not confirmed".

| Yang diuji | Hasil |
|---|---|
| Ekstensi dimatikan tepat setelah membuka tab, di Helium | Sebelum perbaikan: "Not confirmed" walau tab terbuka. Sesudahnya: terbuka, satu tab saja |

Pemicu pastinya di laptop pelapor belum diketahui.
