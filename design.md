# Stowy · Panduan desain antarmuka

**Versi 1.3 · 31 Desember 2026 · Windows 11 · Bahasa antarmuka Inggris, dengan pilihan Indonesia**  
[Tujuan produk](PRD.md) · [Perilaku dan kriteria uji](FRD.md)

Gunakan dokumen ini untuk menyiapkan desain di Figma dan menerjemahkannya ke aplikasi desktop. Ukuran di sini adalah acuan awal dalam piksel logis pada skala 100%. Semua contoh memakai data ilustratif. Teks di dokumen ini ditulis dalam versi Indonesianya. Padanan Inggris, yang tampil sebagai bahasa awal, ada di [i18n.ts](app/src/i18n.ts). Hasil uji pada aplikasi alpha ada di [hasil uji](docs/alpha/hasil-uji.md).

## 1. Arah visual

**Stowy adalah rubah yang menyimpan pekerjaanmu di sakunya.** Karakter: hangat, jenaka, dan tenang saat file berisiko. Warna dan kekayaan visual berkumpul di satu momen pada tiap layar, yaitu maskot atau satu kartu gradasi. Kartu, daftar, dan formulir di sekitarnya tetap putih dan netral agar nama file cepat terbaca.

| Elemen | Keputusan visual | Fungsi |
|---|---|---|
| Momen utama | Maskot rubah atau satu kartu gradasi per layar | Memberi pusat perhatian dan identitas |
| Gradasi | Raspberry ke coral, lalu peach hanya sebagai cahaya tepi | Menandai ruang kerja aktif dan aksi utama |
| Permukaan | Netral hangat dan kartu putih tanpa tepi | Menjaga isi tetap mudah dipindai |
| Ciri khas | Rubah yang mengintip dari balik kolom, dengan saku ritsleting di perut saat badannya terlihat | Mengingatkan bahwa Stowy menyimpan pekerjaan |
| Material | Kaca buram pada cangkang panel cepat | Mempertahankan hubungan dengan desktop |
| Risiko | Bidang solid, tanpa maskot, ikon dan kata kerja jelas | Mencegah salah persepsi tentang file asli |

### Aturan gradasi

1. Paling banyak dua tempat bergradasi per layar di luar maskot: satu kartu aktif dan satu tombol utama. S02, S03, S06 dan S08 boleh memakai kepala bergradasi sebagai momen utamanya.
2. Teks putih hanya berada di rentang `gradient.end` sampai `gradient.start`. Bagian `gradient.coral` dan `gradient.peach` tidak membawa teks putih, karena coral terang hanya memberi kontras sekitar 3:1.
3. Gradasi tidak dipakai pada teks, ikon kecil, garis tepi, centang, peringatan, atau baris daftar biasa.
4. Merah coral adalah warna merek, bukan tanda bahaya. Kegagalan memakai bata tua dengan ikon dan teks. Hal yang masih bisa diperbaiki memakai kuning peringatan.

### Maskot

Rubah bergaya vektor datar: kepala lebar, telinga tegak, tangan terbuka, dan saku ritsleting di perut. Gradasinya bergerak dari raspberry di telinga ke coral lalu peach di badan. Tanpa garis luar, tekstur bulu, atau bayangan. Matanya bulat dengan satu titik cahaya, tanpa mulut tersenyum lebar. Pengecualiannya pose senang, yang memakai mata melengkung dan mulut kecil terbuka.

| Aset | Dipakai di | Aturan |
|---|---|---|
| `assets/brand/maskot.svg` | Pose dasar untuk materi merek | Dipakai bila tidak ada pose yang lebih tepat di tabel pose. |
| `assets/brand/maskot-terbuka.svg` | Materi pengenalan selain landing page | Saku terbuka berisi dokumen dan tab. |

**Pose menurut keadaan.** Satu pose mewakili satu keadaan, sehingga perubahan pose selalu punya arti.

| Berkas di `assets/brand/pose/` | Keadaan | Dipakai di |
|---|---|---|
| `melambai.svg` | Menyambut | S01, S02 |
| `dokumen.svg` | Memilih yang akan disimpan | Materi pengenalan |
| `tas.svg` | Ruang kerja sudah tersimpan | Setelah menyimpan di S03 |
| `mencari.svg` | Sebagian item belum siap | Materi pengenalan. S06 memakai banner sesinya |
| `senang.svg` | Semua item terverifikasi terbuka | Materi pengenalan |
| `tidur.svg` | Belum ada isi | Koleksi, arsip, dan pencarian kosong |

- Di kepala layar, rubah mengintip dari balik kolom atau kartu dengan wajah dan benda di tangannya terlihat. Lebar kepala rubah minimal 130 px. Seluruh badan hanya ditampilkan bila tingginya minimal 200 px.
- Jangan pakai `senang.svg` selama ada item yang gagal, dilewati, atau baru berstatus permintaan terkirim. Untuk keadaan itu pakai `mencari.svg`.
- Satu layar hanya memuat satu rubah, kecuali banner sesi (lihat S08). Pose tidak berganti sendiri saat pengguna diam.

- Jangan tampilkan maskot di S03a, S05, S06a, S07, dialog hapus, pemulihan data, atau di dekat pesan kegagalan. S06 boleh memakainya bila sebagian item berhasil, dengan masalah di kartu terpisah.
- Maskot bersifat dekoratif bagi pembaca layar. Jangan menaruh informasi hanya pada ekspresinya.
- Pada kontras tinggi, gambar dan gradasi diganti warna sistem. Pada mode Solid, gambar tetap ada tanpa kaca.
- Pakai SVG langsung di aplikasi dan jangan mengubah warnanya mengikuti tema. Latar di belakang rubah harus peach, plum tua, atau netral, bukan raspberry polos yang menyamarkan telinganya.

### Landing page

Halaman di folder `situs` memakai dunianya sendiri: menggulir berarti satu hari berlalu, dari siang ke malam lalu pagi.

- Latar memakai biru langit `#8FD0FF`, biru malam `#0F1A52`, kuning `#FFD84A`, dan putih, supaya rubah merah menonjol. Jangan memakai latar cokelat, plum, atau peach di halaman ini.
- Rubah hanya tampil sebagai kepala besar yang dipotong tepi layar. Tiap kemunculan punya ekspresi sendiri: melihat, tidur, menutup mata, dan mengintip.
- Halaman berbahasa Inggris, termasuk contoh dan tangkapan layarnya.
- Cerita bergerak hanya mengikuti guliran. Bila pengunjung meminta gerak dikurangi, isinya tampil sebagai halaman biasa.

### Logo

Logo Stowy adalah kepala rubah yang sama dengan maskot. Tulisan “Stowy” memakai Schibsted Grotesk Bold di sebelah kanannya.

| Aset | Ukuran | Aturan |
|---|---|---|
| `assets/brand/logo.svg` | 32 px ke atas | Bentuk penuh dengan telinga dalam dan titik cahaya mata |
| `assets/brand/logo-kecil.svg` | 16 sampai 24 px | Mata dan hidung lebih besar, detail kecil dihapus. Dipakai untuk tray (sampai 48 px) dan bilah judul. |
| `assets/brand/logo-satu-warna.svg` | Semua ukuran | Untuk kontras tinggi dan cetak satu warna. Gunakan warna sistem atau putih di latar gelap. |

Di luar ubin ikon, beri ruang kosong minimal seperempat lebar logo di sekelilingnya. Jangan memutar, memberi garis luar, atau memasang logo di atas gradasi raspberry.

### Ikon aplikasi

Ikon aplikasi memakai kepala rubah di atas ubin plum tua `#5A1A30` ke `#2E0C1A`. Ubin menjaga siluetnya tetap jelas di bilah tugas terang dan gelap.

| Berkas | Isi | Dipakai untuk |
|---|---|---|
| `assets/icons/stowy.ico` | 16, 20, 24, 32, 40, 48, 64, 128, 256 px | Aplikasi, installer, bilah tugas |
| `assets/icons/tray.ico` | 16, 20, 24, 32, 40, 48 px, tanpa ubin | Tray |
| `assets/icons/chrome/icon-16.png`, `icon-32.png`, `icon-48.png` | Ubin penuh | Bilah alat dan halaman ekstensi |
| `assets/icons/chrome/icon-128.png` | Ubin 96 px dengan tepi transparan 16 px | Instalasi dan Chrome Web Store |

Master ubin adalah `assets/brand/ikon-aplikasi.svg` untuk 40 px ke atas dan `ikon-aplikasi-kecil.svg` untuk 32 px ke bawah. Bila logo berubah, render ulang tiap ukuran dari masternya, jangan mengecilkan versi 256 px.

### Ikon tas

Ikon tas menandai ruang kerja milik pengguna. Rubah mewakili Stowy sendiri, jadi keduanya tidak saling menggantikan.

Gambar tas khusus Stowy dengan grid dasar 32 × 32. Badan membentang dari x=3 sampai 29, y=9 sampai 28, radius 6. Pegangan selebar 12 berada di tengah, bagian atas di y=4. Satu garis bukaan di y=15 dan satu tarikan pendek di ujung cukup untuk mengenali bentuknya.

- Pada 16 px, gunakan siluet dua warna dengan ruang negatif di pegangan. Hilangkan detail ritsleting yang melebur.
- Pada 32–40 px, tampilkan satu lipatan, pegangan dan tarikan ritsleting. Gunakan tas kerja, ransel atau map yang dapat dipilih pengguna. Bentuk memberi pembeda tambahan di luar warna.
- Pada 64 px di detail, tampilkan maksimal tiga potongan ikon jenis item dari balik bukaan. Jangan mengambil thumbnail isi dokumen atau desktop.
- Semua tas memiliki tapak optis yang sama. Ikon kecil aplikasi menggunakan sumber lokal yang diizinkan atau simbol jenis dokumen. Tidak ada permintaan favicon eksternal.
- Pilihan tas disimpan sebagai `iconKey` dari set bawaan. Jika kunci sudah tidak tersedia, kembalikan ke tas kerja. Tema dan stiker komunitas berada di P2.

## 2. Material kaca di Windows

Acuan desain berasal dari panduan Windows untuk [Acrylic](https://learn.microsoft.com/en-us/windows/apps/design/style/acrylic) pada permukaan sementara dan [Mica](https://learn.microsoft.com/en-us/windows/apps/design/style/mica) pada jendela yang bertahan lama. Mica mengambil nuansa wallpaper dan bersifat opak. Bedakan hasil itu dari transparansi langsung ke jendela di belakang.

### 2.1 Anatomi material

| Lapisan dari belakang | Panel cepat S02 | Koleksi S08 dan pengaturan S09 |
|---|---|---|
| Latar | Desktop milik pengguna, tanpa screenshot | Mica jika didukung, jika tidak pakai `canvas` |
| Cangkang | Satu lapis Acrylic native bila stabil | Bilah judul menyatu dengan latar |
| Tepi | Garis dalam 1 px dan satu bayangan luar | Garis jendela sistem, tanpa bayangan tambahan |
| Bidang baca | Kepala maskot di atas, lalu kartu `surface` untuk pencarian dan daftar | Bidang solid menyatu untuk daftar dan detail |
| Kontrol | Satu kartu gradasi untuk baris aktif dengan tombol putih | Kontrol solid, pembatas tipis antarwilayah |

**Penerapan pada desain.** Di Figma buat varian simulasi kaca dengan background blur 28 px, tint terang `#F8F5F4` pada 90% atau tint gelap `#1B1517` pada 90%, highlight sisi atas putih 60% atau 16%. Gunakan bayangan luar netral hangat `0 16 44 0 #26171A3D` pada tema terang dan `0 16 44 0 #26171A80` pada tema gelap. Jangan memakai bayangan berwarna coral. Jika sistem sudah menggambar bayangan, hapus bayangan buatan.

**Penerapan pada desktop.** Minta backdrop native di level jendela hanya ketika tersedia dan teruji. Nilai blur Figma adalah target tampilan, bukan parameter yang dijamin tersedia di Windows. Jangan menumpuk blur CSS di atas Acrylic. Efek CSS di dalam WebView tidak dengan sendirinya memburamkan desktop. Gunakan komposisi solid jika kendali host tidak cukup.

### 2.2 Urutan keputusan material

1. Kontras tinggi atau forced colors aktif → warna sistem, tanpa blur, tanpa bayangan untuk batas kontrol.
2. Pengguna memilih Solid, transparansi Windows dimatikan, penghemat daya aktif, atau material gagal → gunakan `canvas` dan `surface` solid. Hindari kilatan transparan pada frame pertama.
3. Dialog penutupan, perbaikan data, atau kesalahan → latar solid meski pengguna memilih Adaptif.
4. Panel cepat yang aktif → Acrylic satu lapis. Jika fokus hilang dan panel tetap ada karena dialog, ganti ke solid.
5. Jendela besar → Mica atau solid. Pada desktop jarak jauh dan perangkat yang tersendat, utamakan solid. Jangan mengambil salinan wallpaper sebagai pengganti.

Perubahan material tidak mengubah ukuran, posisi elemen, fokus keyboard atau pilihan. Mode gerak terbatas diatur terpisah dari transparansi.

## 3. Token warna

Nama token menyatakan fungsi agar dapat dipakai sebagai variabel Figma dan tema aplikasi. Nilai merupakan usulan sRGB. Pasangan teks diukur pada permukaan akhir, terutama saat material dipengaruhi wallpaper.

| Token | Terang | Gelap | Penggunaan |
|---|---|---|---|
| `canvas` | #F8F5F4 | #1B1517 | Dasar jendela dan pengganti material |
| `surface` | #FFFFFF | #272022 | Kartu, area baca, dialog |
| `surface.hover` | #FBF1EF | #33292C | Baris ditunjuk |
| `surface.selected` | #FFE6E1 | #4A2730 | Pilihan di daftar dan filter, disertai indikator bentuk |
| `text.primary` | #26171A | #FBF3F2 | Judul, nama file, isi utama |
| `text.secondary` | #6A5458 | #CDB8BB | Jumlah item, waktu, lokasi |
| `accent.text` | #BE1E43 | #FF9DA1 | Tombol teks dan angka terpilih |
| `action.fill` | #D12549 | #FF8E93 | Centang aktif dan ikon tas |
| `action.hover` | #B91C40 | #FFA8AA | Kontrol solid ditunjuk |
| `action.pressed` | #9E1536 | #F2757D | Kontrol solid ditekan |
| `action.ink` | #FFFFFF | #36080F | Tanda di atas kontrol solid |
| `gradient.end` | #C41F4C | #7F1A3C | Ujung gelap gradasi, tempat teks |
| `gradient.start` | #D9304D | #A92745 | Tengah gradasi, batas akhir teks |
| `gradient.coral` | #F8707F | #C9455F | Cahaya gradasi, tanpa teks |
| `gradient.peach` | #FFCBBE | #5E2B37 | Kepala S02, S03 dan S06, serta cahaya tepi kartu |
| `gradient.ink` | #FFFFFF | #FFFFFF | Teks di atas gradasi raspberry |
| `onGradient.fill` | #FFFFFF | #FFFFFF | Tombol di atas gradasi |
| `onGradient.ink` | #A81A3C | #A81A3C | Label tombol di atas gradasi |
| `focus` | #A81A3C | #FFB3B4 | Garis fokus pada bidang baca |
| `stroke.control` | #8C7074 | #A48B8F | Batas kontrol yang wajib terlihat |
| `stroke.divider` | #EDE3E1 | #40353A | Pemisah dekoratif antarkelompok |
| `success.ink` | #17603F | #8FE0B5 | Aksi selesai, dilengkapi ikon centang |
| `warning.fill` | #FFF0D2 | #40311A | Bidang butuh perhatian |
| `warning.ink` | #744300 | #FFD995 | Judul dan isi peringatan |
| `danger.fill` | #F3E4E1 | #3A1D1A | Bidang kegagalan atau konfirmasi hapus |
| `danger.ink` | #7A1D12 | #FFB9A8 | Aksi destruktif dan pesan gagal |
| `zipper` | #C97A45 | #E09A66 | Ritsleting pada ikon, tidak dipakai sebagai teks |

Tombol utama memakai gradasi `gradient.end` ke `gradient.start`. Saat ditunjuk, seluruh gradasi memakai `gradient.end`. Kartu aktif menambahkan `gradient.coral` mulai 65% lebarnya. Fokus di atas gradasi memakai garis putih 2 px dengan celah 2 px.

**Aturan kontras.** Acuan WCAG 2.2 AA ialah minimal 4,5:1 untuk teks normal, 3:1 untuk teks besar dan 3:1 untuk bagian kontrol penting terhadap latar yang bersebelahan. Target internal Stowy tetap 4,5:1 untuk seluruh teks operasional. Jika satu sampel kaca gagal, tambahkan bidang solid di belakang konten, lalu uji kembali. Jangan mengecilkan opacity seluruh baris untuk menyatakan tidak tersedia. Sediakan alasan yang terbaca.

### Hasil pemeriksaan nilai warna

Perhitungan luminans relatif sRGB pada 68 pasangan token solid, mencakup dua tema, menghasilkan nilai minimum berikut. Hasil ini memeriksa palet, belum mencakup transparansi, wallpaper, atau hasil render kontrol Windows.

| Kelompok | Pasangan diuji | Rasio terendah |
|---|---:|---:|
| Teks utama, sekunder dan sukses pada canvas, surface, hover dan selected | 24 | 5,84:1 |
| Teks aksen pada empat bidang baca | 8 | 5,11:1 |
| Tanda di atas kontrol solid pada tiga keadaan | 6 | 5,16:1 |
| Teks putih pada `gradient.start` dan `gradient.end` | 4 | 4,69:1 |
| Teks pada bidang peringatan | 4 | 7,32:1 |
| Teks pada bidang kegagalan dan surface | 6 | 8,45:1 |
| Fokus dan tepi kontrol pada empat bidang baca | 16 | 3,77:1 |

Judul di kepala layar memakai `text.primary` di atas `gradient.peach`, dengan kontras 11,92:1 pada tema terang dan 10,23:1 pada tema gelap.

## 4. Tipografi, ukuran, dan grid

Gunakan **Schibsted Grotesk** untuk seluruh antarmuka, dengan fallback Segoe UI Variable lalu sans-serif sistem. Huruf ini berlisensi terbuka (OFL), judul tebalnya cukup kuat di samping maskot, dan tampilannya sama di Figma maupun aplikasi. Sertakan berkas font di dalam installer, jangan mengunduhnya saat aplikasi berjalan. Gunakan Cascadia Mono atau Consolas hanya untuk shortcut dan detail teknis yang perlu dibedakan karakter demi karakter. Angka pada hitungan memakai lebar tetap bila font mendukung.

| Peran | Ukuran / tinggi baris | Bobot | Contoh |
|---|---|---|---|
| Judul jendela dan momen utama | 30 / 36, spasi huruf -2% | 700 | Lanjut dari mana? |
| Judul dialog | 22 / 28, spasi huruf -1% | 700 | 8 item tersimpan |
| Judul kelompok | 16 / 24 | 600 | Perlu diperiksa |
| Nama ruang kerja | 15 / 22 | 600 | Analisis Sistem |
| Isi dan tombol | 14 / 20 | 400 atau 600 | Lanjutkan |
| Informasi pendukung | 13 / 18 | 400 | 5 tab, 2 file, 1 proyek |
| Shortcut | 12 / 16 | 500 | Ctrl + Alt + Space |

- Skala ruang 4, 8, 12, 16, 20, 24, 32, 40. Jarak ikon–teks 8, antaritem terkait 12, antarkelompok 24. Margin panel 20 dan jendela besar 28.
- Radius cangkang panel kaca mengikuti sudut jendela Windows, karena Acrylic native tidak bisa memakai radius sendiri. Radius 24 di Figma hanya simulasi. Dialog 20, kartu 16, bidang input 12, baris daftar 10, centang 6. Tombol berbentuk kapsul dengan radius 20. Jangan memaksakan sudut kustom saat Windows menggambar bingkai.
- Tinggi input pencarian 44, tombol utama 40, kontrol ikon 36 dengan glyph 16–20. Sasaran klik minimum internal 32 × 32, tindakan penting disarankan 40 × 40. Untuk mode sentuh sediakan target 44 × 44.
- Fokus berupa garis 2 px dengan celah 2 px di luar komponen. Gunakan warna sistem di mode kontras tinggi. Pastikan ring tidak terpotong oleh overflow.
- Ikon tindakan dari keluarga Fluent System Icons dengan berat Regular untuk aksi, Filled untuk pilihan aktif yang memerlukan pembeda. Padukan dengan ikon tas khas Stowy. Gunakan teks untuk operasi tutup, hapus dan ubah lokasi.

## 5. Peta layar

~~~text
S01 Mulai ─── S02 Panel cepat ─── S03 Simpan sesi ──┬── Simpan saja
                │      │                            └── S05 Tinjau penutupan
                │      └── Lanjutkan ────────────────── S06 Proses dan hasil
                │                                             │
                ├── S08 Koleksi ── S04 Perbarui               └── S07 Perbaiki
                └── S09 Pengaturan
~~~

S03a adalah langkah tinjau alamat di dalam S03 atau S04. S06a adalah langkah memilih tab di dalam S06. Keduanya menggantikan isi jendela sementara dan tidak membuka dialog bertumpuk.

S03 dan S04 memakai komponen pemilih yang sama. S05–S07 berada dalam jendela alur aktif. Jangan menumpuk beberapa dialog transparan. Kembali dari S07 mempertahankan ringkasan, posisi scroll, dan item lain.

### S01 · Mulai dan hubungkan Chrome

Ukuran acuan 560 × 460. Kepala bermaskot setinggi 160 dengan judul **Simpan pekerjaan yang ingin dilanjutkan**. Jelaskan dalam dua kalimat: “Stowy menyimpan lokasi file dan tab pilihanmu. Simpan perubahan dokumen di aplikasi asal.”

Tampilkan shortcut yang bisa diuji, checkbox mulai saat masuk Windows, dan bagian integrasi opsional. **Hubungkan Chrome** membuka listing resmi di Chrome Web Store bila ekstensi belum terpasang, lalu menampilkan verifikasi kode. Saat menunggu, tampilkan “Pasang ekstensi Stowy di Chrome, lalu kembali ke sini” dengan aksi **Periksa sambungan** dan **Lewati**. Jika versi tidak cocok, sebut pihak yang perlu diperbarui. **Lewati** masuk ke panel tanpa izin. Jangan jadikan izin Chrome syarat pembuatan ruang kerja.

### S02 · Panel cepat

Lebar ideal 560, tinggi mengikuti isi hingga 620 atau tinggi area kerja dikurangi 32, ambil yang lebih kecil. Posisikan di monitor aktif, sedikit di atas pusat vertikal. Kepala bergradasi peach memudar ke cangkang kaca. Rubah melambai dari balik kolom pencarian di sisi kanan. Search dan daftar berperilaku sebagai satu panel.

~~~text
 [logo] Stowy                   (maskot)       (Koleksi) (Pengaturan)
 Lanjut dari mana?

 [ Cari ruang kerja, file, atau situs…                         ]
 [ +  Simpan sesi              Pilih dari yang sedang terbuka  ]

 Baru digunakan
 ╔═ kartu gradasi ═════════════════════════════════════════════╗
 ║ [tas]  Analisis Sistem                        (Lanjutkan)   ║
 ║        5 tab, 2 file, 1 proyek                              ║
 ║        Lanjutkan diagram aktivitas dari alur persetujuan    ║
 ╚═════════════════════════════════════════════════════════════╝
   [tas]  Laporan magang                              Kemarin
          2 file, 1 folder

 Tab  Pindah fokus         Enter  Lanjutkan         Esc  Tutup
~~~

- Kepala maskot 204 dengan 46 terbawah tertutup pencarian. Bila tinggi area kerja kurang dari 640, ringkas kepala menjadi 96 tanpa maskot. Koleksi dan Pengaturan berupa tombol ikon putih 36 dengan label aksesibel dan tooltip.
- Pencarian 44, aksi Simpan sesi 44. Baris normal min. 64, baris dengan catatan min. 84. Gunakan satu area scroll untuk hasil. Nama dan catatan lebih penting daripada waktu.
- Baris aktif menjadi kartu gradasi dengan tombol putih **Lanjutkan**. Gradasi berpindah mengikuti pilihan keyboard, sehingga hanya ada satu kartu bergradasi. Klik nama untuk membuka detail. Klik tombol atau tekan Enter dari daftar untuk melanjutkan. Jangan memicu keduanya dari klik yang sama.
- Sediakan aksi yang setara untuk keyboard dan input sentuh. Footer shortcut menyesuaikan fokus. Pada pencarian berisi teks, petunjuk Escape berubah menjadi “Bersihkan”.
- Pertama kali, ganti bagian daftar dengan “Belum ada ruang kerja. Pilih file, folder, atau tab yang ingin dibuka lagi.” Gunakan satu tindakan **Simpan sesi**.

### S03 · Simpan sesi

Halaman di jendela utama. Kolom kiri 280 berisi ikon, nama, dan catatan, sedangkan kolom kanan berisi daftar yang bisa dicentang. Header dan footer tetap terlihat. Badan bergulir, termasuk catatan bila ruang vertikal terbatas.

~~~text
 Simpan sesi                                               Tutup

 [tas v]  [ Analisis Sistem                                    ]
 [ Cari item…                        ]  Tambah file   Pindai ulang

 Pilihan                                              8 terpilih
 [-]  Chrome                                            5 dari 10
      [x] Metode penelitian                  jurnal.example.org
      [x] Referensi diagram                  diagram.example.org
          … 3 tab terpilih dan 5 lainnya
 [-]  Word                                               1 dari 2
      [x] Laporan.docx                              D:/Kuliah/
      [ ] CV.docx                                  D:/Pribadi/
 [x]  Diagram.vpp                               Visual Paradigm
 [x]  SistemInformasi                                    VS Code

 Catatan untuk nanti
 [ Lanjutkan diagram aktivitas dari alur persetujuan            ]
 [x] Ingat tata letak

 Stowy menyimpan lokasi item. Simpan perubahan di aplikasi asal.
                         Batal    Simpan & tutup   [Simpan saja]
~~~

Kelompok **Sedang terbuka** muncul di atas tombol tambah dan berisi satu baris per dokumen, folder, proyek, atau aplikasi. Baris kedua menyebut aplikasinya dan lokasinya, misalnya “Word · D:/Kuliah”, atau **Hanya aplikasinya** bila isinya tidak dikenali. Lokasi dugaan diberi baris **Periksa lokasinya sebelum menyimpan** dengan warna peringatan. Tidak ada baris yang tercentang di awal. Yang ditambah manual masuk kelompok **Pilihan**.

Tab tampil dalam satu kelompok per jendela browser, misalnya **Tab Google Chrome, jendela 1**, dengan hitungan dan tombol **Pilih semua** yang berubah menjadi **Kosongkan** bila ada yang tercentang. Baris kedua hanya memuat situs dan halamannya, tanpa parameter. Alamat yang dibersihkan diberi peringatan dan harus dicentang sendiri. Bila belum ada browser tersambung, tampilkan satu baris ajakan dengan tombol **Hubungkan browser** yang membuka S09.

Tanda elipsis di sketsa mempersingkat contoh. Aplikasi harus menampilkan daftar lengkap saat diperluas. **Tambah file** membuka pilihan file, folder, proyek VS Code, atau tautan. Tampilkan sumber yang belum terhubung dengan tindakan yang jelas. Jika tidak ada item valid, beri alasan dekat tombol simpan.

Kotak centang mengubah pilihan. Chevron terpisah membuka atau menutup grup. Gunakan kotak bertanda minus untuk sebagian. Jumlah selalu dibaca beserta satuannya. Nama file panjang dipotong di tengah dengan ekstensi dan pembeda direktori tetap terlihat. Detail lengkap tersedia melalui fokus atau tindakan **Lihat lokasi**.

### S03a · Tinjau alamat

Permukaan solid dengan ukuran S03. Muncul saat pengguna menyimpan alamat yang diblokir atau memilih **Tinjau alamat** pada baris tab.

~~~text
 Tinjau alamat                                           1 dari 2

 Alamat ini mungkin berisi akses pribadi
 Metode penelitian                          jurnal.example.org

 Alamat bersih
 https://jurnal.example.org/artikel?id=••

 Dibuang      token = ••••••••                    Tampilkan nilai
 Disimpan     id = ••

 ( ) Pakai alamat bersih
     Halaman mungkin tidak terbuka sama seperti sekarang.
 ( ) Lewati tab ini

 Tab asli tetap terbuka.
 Kembali                                               [Lanjut]
~~~

- Tidak ada pilihan awal. **Lanjut** aktif setelah pengguna memilih. Setelah alamat terakhir, kembali ke S03 dengan hitungan baru. Pengguna tetap menekan tombol simpan.
- Pratinjau alamat bersih menyamarkan nilai parameter yang belum dikenali sebagai aman. **Tampilkan nilai** berlaku untuk alamat yang sedang ditinjau dan kembali tersamar saat berpindah.
- Untuk kredensial tertanam, hanya tampilkan **Lewati tab ini** beserta alasannya. Untuk parameter biasa, tampilkan checkbox **Simpan parameter** yang awalnya aktif, tanpa warna bahaya.
- Tombol **Kembali** mempertahankan pilihan item, nama, dan catatan. Fokus awal pada judul alamat.

### S04 · Perbarui

Pertahankan nama dan ikon ruang kerja. Kelompokkan perubahan ke dalam **Tersimpan**, **Baru**, dan **Tidak sedang terbuka**. Beri penjelasan singkat bahwa item terakhir tetap disimpan. Item baru belum dicentang. Penghapusan memakai **Keluarkan dari daftar** dan dapat dibatalkan sebelum komit.

Contoh setelah memilih dua jurnal tambahan: **8 tersimpan + 2 baru = 10 item**. Footer menampilkan **Batal** dan **Perbarui 10 item**. Jangan sediakan penutupan langsung dari alur edit ini. Jika revisi bentrok, pertahankan draf untuk dibandingkan dan tampilkan **Tinjau perubahan**.

### S05 · Tinjau penutupan

Permukaan solid 620 × tinggi adaptif, tanpa maskot. Gradasi hanya pada tombol konfirmasi. Urutan informasi selalu hasil penyimpanan, hal yang perlu diperiksa, item yang dapat ditutup, dan konfirmasi final. Jangan menggunakan animasi keberhasilan penuh pada langkah ini.

~~~text
 8 item tersimpan di Analisis Sistem
 Belum ada yang ditutup.

 Perlu diperiksa
 Diagram.vpp      Status simpan belum diketahui    Buka di aplikasi
 SistemInformasi  Ada terminal yang belum diperiksa   Tetap terbuka

 Bisa ditutup
 [x] Laporan.docx                 Perubahan sudah tersimpan

 Tab Chrome
 [ ] Tutup juga 5 tab ini                          Lihat daftar
     Isi formulir dan draf di situs tidak tersimpan di Stowy.

 Periksa lagi            Biarkan semua terbuka    [Tutup 1 item]
~~~

Contoh di atas mengasumsikan adaptor Word dapat memastikan simpan dan penutupan individual. Bila tidak, pindahkan file ke kelompok perlu diperiksa. Jika adaptor tidak dapat menutup tab dengan aman, ganti checkbox dengan petunjuk menutup manual. Menekan Enter tidak boleh menutup item sampai fokus benar-benar berada pada tombol konfirmasi. Fokus awal pada judul atau tindakan aman.

Saat pengguna kembali dari aplikasi asal, tampilkan “Memeriksa status terbaru…” dan nonaktifkan tombol tutup sampai selesai. Pertahankan posisi scroll. Item yang baru bisa ditutup pindah kelompok tanpa dicentang, dan perubahannya diumumkan. Jika tinjauan kedaluwarsa, ganti tombol tutup dengan **Periksa lagi** serta teks “Tinjauan ini perlu diperbarui. Belum ada item tambahan yang ditutup.” Jangan tampilkan hitungan mundur.

### S06 · Proses dan hasil

Lebar acuan 560. Kepala maskot memuat nama ruang kerja dan hitungan besar, misalnya “7 dari 8 item siap”. Kartu catatan menumpuk di tepi bawahnya, diikuti kartu masalah lalu daftar item. Bila tidak ada item yang siap, hilangkan maskot dan pakai kepala solid. Tampilkan nama ruang kerja, catatan dan hasil per item. Gunakan penghitung “5 dari 8 item diperiksa” jika jumlah pasti. Untuk satu aplikasi tanpa kemajuan terukur gunakan teks “Menunggu Word” dan indikator singkat. Jangan menampilkan persen simulasi.

| Hasil | Judul contoh | Aksi utama |
|---|---|---|
| Simpan saja | 8 item tersimpan. Semua jendela tetap terbuka. | Lihat ruang kerja |
| Tutup sebagian | 8 item tersimpan. 1 ditutup, 7 tetap terbuka. | Tinjau item |
| Hasil tutup belum pasti | 1 penutupan belum terkonfirmasi. | Periksa jendela |
| Lanjutkan lengkap | 8 item siap. | Kembali bekerja |
| File berpindah | 7 dari 8 item siap. Diagram.vpp tidak ditemukan. | Cari file |
| Pembuka tanpa bukti | Permintaan terkirim. Periksa apakah file sudah terbuka. | Lihat detail |
| Dibatalkan | Proses dihentikan. Item yang sudah dibuka tetap terbuka. | Tinjau hasil |
| Beberapa tab cocok | 7 dari 8 item siap. 1 item menunggu pilihanmu. | Pilih tab |

Ringkasan parsial tetap terlihat sampai ditutup pengguna. Notifikasi di luar aplikasi tidak boleh menyertakan nama file, URL, atau isi catatan. Jika pengguna membatalkan setelah operasi berjalan, hentikan animasi antrean dan tunjukkan sisa yang belum diproses.

### S06a · Pilih tab yang cocok

Permukaan solid dengan ukuran S06. Dibuka lewat **Pilih tab**, tidak muncul tiba-tiba saat item lain masih diproses.

~~~text
 Pilih tab untuk Referensi diagram
 Dua tab terbuka memakai alamat yang sama.

 ( ) Referensi diagram        Jendela 1, tab ke-3        Aktif
 ( ) Referensi diagram        Jendela 2, tab ke-7

 ( ) Buka salinan baru

 Tab lain tidak dipindahkan atau ditutup.
 Kembali              Lewati              [Gunakan pilihan]
~~~

- Tidak ada pilihan awal. Bedakan tab dengan nomor jendela, posisi, dan status aktif. Jangan mengambil gambar halaman.
- **Kembali** menyisakan status Perlu tindakan. **Lewati** mencatat item sebagai dilewati tanpa menghapus referensi.
- Jika tab berubah saat memilih, muat ulang daftar, kosongkan pilihan, dan umumkan “Daftar tab berubah. Pilih lagi.”
- Jika beberapa item membutuhkan pilihan, tampilkan satu per satu dengan penghitung. Tab yang sudah dipakai tidak ditawarkan lagi.

### S07 · Perbaiki

Ukuran acuan 540 × 400. Tampilkan nama item serta lokasi sebelumnya. **Cari file** membuka pemilih Windows. Tampilkan lokasi baru secara berdampingan atau bertumpuk, jelaskan “Ruang kerja ini akan memakai lokasi baru.” Lakukan perubahan hanya melalui **Ganti lokasi**. Aksi **Lewati** dan **Batal** mempertahankan referensi lama. Setelah berhasil, tampilkan **Coba lagi untuk 1 item**.

Gunakan komponen yang sama untuk pembuka hilang dan Chrome terputus dengan tindakan yang relevan. Untuk data lokal rusak, gunakan layar pemulihan baca-saja, tanpa tombol hapus sebagai tindakan awal.

### Bilah judul

Tiga tombol bulat 14 px berada di atas navbar dengan bidang klik 24 × 28: merah **Tutup**, kuning **Kecilkan**, hijau **Besarkan atau pulihkan**. Lambangnya selalu terlihat, supaya artinya tidak bergantung pada warna. Jendela digeser lewat bagian atasnya.

### S08 · Sesi

Semua layar selain panel cepat ada di satu jendela 1100 × 720 dengan navbar 216 di kiri. Rancangannya ada di halaman Figma **Dashboard (usulan)**.

~~~text
 (o)(o)(o)          Sesi                          [ Cari…      ]
 [+ Simpan sesi]    +------------------------------------------+
                    | Lanjutkan yang terakhir                  |
 [#] Sesi           | Analisis Sistem                 (rubah)  |
 [#] Favorit        | [Lanjutkan]                              |
 [#] Arsip          +------------------------------------------+
 ---------------    Sesi lainnya
 [#] Tab browser •  +-----------+ +-----------+ +-----------+
 [#] Pengaturan     | (rubah)   | | (rubah)   | | (rubah)   |
 [#] Masukan        | Laporan   | | Skripsi   | | Belanja   |
 Stowy 0.1.0        +-----------+ +-----------+ +-----------+
~~~

- **Navbar:** tiap baris punya ubin ikon 26 berwarna tetap. Titik hijau di Tab browser berarti tersambung. Di bawah 780 px navbar menyusut menjadi ikon, dan namanya tetap terbaca oleh pembaca layar.
- **Detail sesi:** banner berisi ikon 64, nama, catatan, dan **Lanjutkan semua**. **Ubah** berupa tombol, sedangkan favorit, arsip, dan hapus berupa ikon berlabel. Setiap item memiliki tombol **Buka** dan ikon **Hapus dari sesi**. Arsip hanya menyediakan **Pulihkan** dan hapus.
- **Berpindah layar:** draf yang belum disimpan selalu ditanyakan dulu. **Hubungkan browser** dari layar simpan tampil di atasnya, supaya drafnya tetap ada.
- **Kembali** ada di detail, ubah sesi, dan hasil. `Alt + panah kiri` berlaku di semua layar.

**Banner.** Sepuluh berkas 644 × 230 di `assets/brand/banner/`, masing-masing dengan satu warna dasar dan rubah setengah badan di kanan. Teks hanya di sisi kiri: biru tua `#0E1A45` di atas warna terang, putih di atas warna gelap. Nomor urutnya tersimpan bersama sesi, jadi jangan diubah. Banner menandai sesinya, bukan keadaan, dan boleh tampil beberapa sekaligus.

**Ikon item.** Selalu ikon asli, dengan garis tepi tipis supaya ikon putih atau hitam polos tetap terlihat di kedua tema.

### S09 · Pengaturan, Tab browser, dan Masukan

Ketiganya halaman terpisah di navbar. **Tab browser** menampilkan status sambungan, tombol **Hubungkan browser** atau **Putuskan**, dan tiga langkah memasang ekstensi dengan tombol **Salin lokasi**. Setelah tersambung, langkahnya dilipat. Penjelasan data yang dibaca selalu terlihat.

Kelompokkan baris pengaturan ke **Umum**, **Tampilan**, **Chrome**, **Data lokal**, dan **Masukan**. Gunakan satu kolom dengan label dan keterangan di kiri, kontrol di kanan. Penjelasan panjang pindah ke bawah label. Tema berupa tiga pilihan: **Ikuti Windows**, **Terang**, dan **Gelap**. Perubahan tema langsung tampak tanpa memindahkan fokus. Bahasa berupa dua pilihan, **English** dan **Bahasa Indonesia**, yang selalu ditulis dalam bahasanya sendiri. Tampilkan alasan “Efek transparansi dimatikan oleh Windows” bila mode Adaptif tidak bisa dipakai.

Pisahkan **Putuskan Chrome** dari **Hapus semua data lokal**. Yang kedua memerlukan konfirmasi lanjutan dengan uraian konsekuensi. Jangan tampilkan kontrol P1 yang belum berfungsi.

**Masukan** berisi **Laporkan bug** dan **Beri saran**. Keterangannya menyebut bahwa formulir GitHub hanya terisi versi Stowy serta Windows, dan bahwa laporan bisa dibaca semua orang. Versi Stowy dan Windows tampil di baris terakhir.

## 6. Perilaku komponen

| Komponen | Varian wajib | Aturan interaksi |
|---|---|---|
| WorkspaceRow | Default, hover, fokus, aktif, arsip, sedang diproses | Nama membuka detail. Lanjutkan memulai operasi. Jangan menaruh tombol di dalam tombol. |
| SourceGroup | Tertutup, terbuka, sebagian, penuh, tidak tersedia | Label pembaca layar menyebut kelompok dan jumlah. Ekspansi bebas dari centang. |
| ItemRow | Dipilih, baru, tidak terbuka, identitas berubah, tidak didukung | Tampilkan satu alasan dan satu tindakan yang dapat dilakukan |
| PrimaryAction | Default, hover, ditekan, fokus, sibuk, tidak tersedia | Satu aksi utama per langkah. Saat sibuk cegah pengiriman ganda dan pertahankan lebar. |
| Search | Kosong, ada isi, mencari, tidak ada hasil | Tawarkan bersihkan kueri. Pertahankan posisi input saat hasil berubah. |
| Notice | Informasi, perhatian, kesalahan, selesai | Ikon dan teks. Peringatan persisten sampai ditangani. |
| OperationRow | Menunggu, berjalan, siap, perlu tindakan, gagal, dilewati | Status berada di kanan pada layar luas, di bawah nama pada mode ringkas |
| ConfirmDialog | Penutupan, penghapusan, buang draf, reset | Fokus terkurung dalam dialog, Escape memilih jalur aman, fokus kembali ke pemicu |

### Teks untuk kondisi yang sering terlewat

| Situasi | Teks | Tindakan |
|---|---|---|
| Tidak ada hasil | Tidak ada ruang kerja yang cocok dengan pencarianmu. | Bersihkan pencarian |
| Chrome belum terhubung | Hubungkan Chrome untuk memilih tab yang sedang terbuka. | Hubungkan Chrome |
| Tab berubah | Halaman ini berubah sejak kamu memilihnya. | Tinjau ulang |
| Alamat sensitif | Alamat ini mungkin berisi akses pribadi. | Tinjau alamat |
| Tinjauan kedaluwarsa | Tinjauan ini perlu diperbarui. Belum ada item tambahan yang ditutup. | Periksa lagi |
| Beberapa tab cocok | Beberapa tab cocok dengan item ini. | Pilih tab |
| Versi ekstensi tidak cocok | Perbarui ekstensi Stowy agar Chrome bisa terhubung lagi. | Buka Chrome Web Store |
| Versi aplikasi tidak cocok | Perbarui Stowy agar Chrome bisa terhubung lagi. | Lihat cara memperbarui |
| Shortcut mungkin dipakai aplikasi lain | Shortcut ini akan membuka Stowy dari aplikasi mana pun. Perintah yang sama di aplikasi lain tidak akan berjalan. | Ganti shortcut |
| File belum punya lokasi | Simpan dokumen di aplikasi asal agar Stowy bisa membukanya lagi. | Buka di aplikasi |
| Penyimpanan gagal | Ruang kerja belum terverifikasi. Tidak ada item yang ditutup. | Periksa lagi |
| Monitor berubah | Jendela disusun di layar yang tersedia. | Lihat detail |
| Aplikasi terputus | Proses sebelumnya terhenti. Stowy tidak mengulang penutupan. | Tinjau hasil |
| Sumber lambat | Sebagian item sudah bisa dipilih. Word belum merespons. | Coba lagi |

Jangan menulis “Semua aman”, “Pekerjaan sudah disimpan” atau “Bisa langsung dimatikan”. Sebut objeknya secara tepat. Waktu relatif memiliki keterangan waktu lokal lengkap saat fokus. Teks pesan menggunakan bahasa sehari-hari tanpa menyalahkan pengguna.

## 7. Gerak dan respons visual

**Momen khas Stowy** hanya terjadi setelah komit terverifikasi. Ikon yang bergerak adalah salinan visual kecil dari jenis item terpilih di dalam panel. Jendela desktop asli tidak dianimasikan atau diambil gambarnya.

| Aksi | Waktu acuan | Gerak dan batas |
|---|---|---|
| Buka panel | 140 ms | Opacity masuk dan perpindahan vertikal 6 px. Pencarian langsung siap menerima input. |
| Hover atau centang | 80–100 ms | Warna permukaan dan bentuk centang. Tanpa mengubah ukuran baris. |
| Buka kelompok | 140 ms | Putar chevron, tampilkan isi. Jangan animasikan tinggi ratusan baris. |
| Daftar berhasil disimpan | 320 ms total | 0–180 ms, maksimal tiga ikon bergerak ke tangan rubah. 180–280 ms, rubah turun sedikit di balik kolom nama. 280–320 ms, maskot menetap. Selain momen ini maskot diam. |
| Lanjutkan | 180 ms | Bukaan tas terbuka sedikit, lalu daftar hasil nyata mengambil alih. Jangan menunggu animasi untuk memulai proses. |
| Gagal | Langsung | Hentikan animasi. Beri fokus pada masalah pertama yang dapat ditangani. |

Kurva masuk usulan `cubic-bezier(0.2, 0, 0, 1)`. Tidak ada gerak saat diam, pantulan tanpa henti, atau suara otomatis. Jika sistem atau pengguna meminta gerak terbatas, hapus transformasi, gunakan perubahan status seketika dan teks hasil yang sama. Perubahan tema tidak memainkan ulang animasi simpan.

## 8. Adaptasi ukuran, input, dan aksesibilitas

### Tata letak adaptif

| Ruang tersedia setelah skala | Perilaku |
|---|---|
| ≥900 px lebar | Navbar lengkap, kartu sesi beberapa kolom. Panel cepat tetap ringkas. |
| 640–899 px | Simpan sesi menjadi satu kolom. Di bawah 780 navbar menyusut menjadi ikon. |
| <640 px | Susun nama, lokasi dan aksi per baris. Tombol footer dapat turun baris. Ubah label sekunder menjadi menu dengan nama aksesibel. |
| Tinggi <560 px | Gunakan jendela mendekati area kerja. Ringkas petunjuk shortcut. Scroll isi, pertahankan tombol utama bila memungkinkan. |
| Teks 200% atau area sangat kecil | Biarkan header/footer ikut bergulir jika menyisakan kurang dari dua baris isi. Jangan menutupi fokus dengan footer lengket. |

Tidak ada batas minimum jendela yang lebih besar dari area kerja. Uji skala 100%, 125%, 150%, 175% dan 200%, perpindahan monitor saat panel terbuka, serta ukuran teks besar. Panel yang tadinya di monitor terlepas harus muncul kembali sepenuhnya di monitor aktif.

### Navigasi keyboard dan pembaca layar

- Di panel gunakan pola combobox dan listbox dengan opsi noninteraktif jika fokus tetap di input. Pisahkan tombol detail dan lanjutkan dari opsi. Alternatif implementasi berupa daftar dengan tombol asli dan fokus bergerak. Jangan menaruh elemen interaktif di dalam opsi listbox.
- Di pemilih gunakan daftar checkbox biasa dengan grup bernama, tombol ekspansi dan status `mixed` yang benar. Space mengubah centang, Tab dan Shift+Tab memindahkan fokus. Dengan filter aktif, beri tahu perubahan pilihan di luar tampilan.
- Gunakan urutan fokus mengikuti tampilan. Escape menutup menu teratas dulu. Editor kotor menampilkan konfirmasi. Operasi yang sudah dikirim tidak dibatalkan diam-diam saat panel hilang.
- Umumkan ringkasan seperti “5 dari 10 tab dipilih” melalui area status yang tidak memotong pembacaan. Kelompokkan event cepat. Gunakan peringatan tegas hanya ketika pengguna perlu bertindak untuk mencegah risiko.
- Tooltip tersedia saat fokus maupun hover. Jangan meletakkan informasi keselamatan hanya pada tooltip. Gunakan label aksesibel untuk ikon tanpa teks.
- Dalam kontras tinggi, pakai warna sistem untuk latar, teks, batas, pilihan dan fokus. Sampaikan setiap keadaan tanpa mengandalkan warna.

## 9. Serah terima desain dan pengujian

**Struktur Figma yang disarankan:** Foundations untuk variabel tema, Components untuk varian, Flows untuk S01–S09 termasuk S03a dan S06a, dan QA untuk situasi tepi. Buat komponen dengan Auto Layout, tinggi mengikuti teks, serta varian Light, Dark, Solid dan Forced Colors. Pisahkan jenis tas dari status proses.

| Paket pemeriksaan | Bukti yang diharapkan sebelum persetujuan |
|---|---|
| Alur inti | Prototipe klik meliputi simpan delapan item, tutup sebagian, lanjut setelah restart, perbaiki satu file, tinjau alamat sensitif, pilih satu dari dua tab yang cocok, dan perbarui menjadi sepuluh |
| Risiko data | S05 membedakan file berubah, status tidak diketahui dan izin tab. Uji dengan orang yang belum pernah melihat aplikasi. |
| Kaca | Bandingkan di atas wallpaper putih, hitam, foto berwarna dan dokumen berteks rapat. Tidak ada teks belakang terbaca menembus bidang keputusan. |
| Aksesibilitas | Seluruh alur inti dapat dilakukan tanpa mouse dan diuji dengan Narrator. Fokus tidak hilang dan hasil parsial diumumkan. |
| Ketahanan | Nama 80 karakter, 200 item, dua file bernama sama, teks 200%, profil putus, jaringan mati, dan monitor terlepas |
| Performa | Bandingkan material adaptif dengan solid pada perangkat acuan FRD. Panel harus tetap menerima input ketika transisi berlangsung. |

### Kriteria siap diterapkan

- [ ] Setiap layar memiliki tujuan, jalan kembali, dan tindakan utama yang jelas.
- [ ] Delapan item pada contoh menghasilkan hitungan yang sama di pemilih, tinjauan, hasil dan detail.
- [ ] Efek kaca tidak bertumpuk. Mode solid tetap mempertahankan hierarki dan identitas tas.
- [ ] Tiap layar memiliki satu momen gradasi atau maskot, dan layar berisiko tidak memakai maskot.
- [ ] Tidak ada teks putih di atas `gradient.coral` atau `gradient.peach`.
- [ ] Setiap kesalahan E01–E18 di FRD memiliki tindakan yang dapat diakses lewat keyboard.
- [ ] Tidak ada animasi sukses sebelum aplikasi memperoleh bukti yang tepat.
- [ ] Persetujuan tutup tab dimulai dari kosong, terpisah dari pilihan menyimpan.
- [ ] Perbedaan hasil “Permintaan terkirim” dan “Terbuka” terlihat jelas.
- [ ] Kontras diukur kembali pada hasil komposisi nyata, bukan hanya nilai token.

## 10. Acuan

- Microsoft Learn, [Acrylic](https://learn.microsoft.com/en-us/windows/apps/design/style/acrylic), [Mica](https://learn.microsoft.com/en-us/windows/apps/design/style/mica), dan [Typography in Windows](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography).
- W3C, [WCAG 2.2](https://www.w3.org/TR/WCAG22/) dan [pola checkbox tiga keadaan](https://www.w3.org/WAI/ARIA/apg/patterns/checkbox/).
- Huruf, [Schibsted Grotesk](https://fonts.google.com/specimen/Schibsted+Grotesk).
- Gaya maskot mengikuti contoh rubah datar bergradasi dari pengelola. Rubah Stowy digambar ulang dengan proporsi, warna, dan saku sendiri.
- Inspirasi suasana, studi kasus UI/UX aplikasi bahasa karya Kris Anfalova. Yang diambil adalah pemusatan warna, kartu putih, dan kedekatan karakter. Maskot, tata letak, dan token Stowy dibuat sendiri.
- Implementasi host, [Tauri Window API](https://v2.tauri.app/reference/javascript/api/namespacewindow/).

Token, ukuran, nama tindakan, durasi dan sketsa merupakan pilihan desain Stowy. Acuan di atas dipakai untuk perilaku material, aksesibilitas dan evaluasi teknis.
