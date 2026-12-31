# Stowy · Functional Requirements Document

**Versi 1.15 · 31 Desember 2026 · Spesifikasi usulan Windows 11 x64**  
[PRD dan prioritas](PRD.md) · [Desain dan teks antarmuka](design.md)

Dokumen ini menentukan perilaku yang harus dapat diuji. **Wajib** berlaku untuk P0. Bagian P1 dan P2 berfungsi sebagai kontrak pengembangan setelah rilis pertama. ID `Fxx` dipakai pada isu implementasi, `Txx` untuk tes dan `Sxx` untuk layar.

## 1. Model kerja dan aturan keselamatan

| Istilah | Arti operasional |
|---|---|
| Ruang kerja | Koleksi referensi bernama milik satu akun Windows. Dapat dilanjutkan berkali-kali. |
| Item | Satu file, folder, proyek, tab, atau aplikasi yang sengaja dipilih. Baris induk dan tata letak tidak dihitung. |
| Kandidat | Informasi sementara dari jendela, adaptor, atau pemilih file. Tidak disimpan sebelum dipilih. |
| Adaptor | Modul yang mengenali jenis aplikasi dan melaporkan kemampuan yang dapat dipastikan. |
| Revisi | Versi daftar item dan catatan yang disimpan dalam satu transaksi. P0 hanya menyajikan revisi terkini. |
| Operasi | Satu permintaan simpan, tutup, atau lanjutkan dengan ID dan hasil per item. |
| Terverifikasi | Ada bukti identitas target dan hasil dari adaptor. Menjalankan perintah saja belum menjadi bukti. |

**Aturan yang tidak boleh dilanggar**

1. Tidak menulis isi file pada P0. Tidak menghapus, memindahkan, atau menimpa file sumber. Tidak pernah mematikan proses target secara paksa.
2. Izin menyimpan alamat tidak memberi izin menutup tab. Izin melanjutkan tidak memberi izin mengambil alih jendela lain.
3. Tidak ada permintaan tutup sebelum revisi lokal berhasil dicatat dan dibaca kembali. Tidak menutup apa pun jika pembacaan verifikasi gagal.
4. Tindakan hanya untuk target yang dipilih dan diperiksa ulang. Jika ditutupnya satu jendela bisa memengaruhi item lain, larang tindakan pada jendela tersebut.
5. Status tidak diketahui, waktu habis, atau respons terlambat tidak boleh diubah menjadi sukses. Jangan mengulang operasi tutup setelah crash.
6. Data dari situs, judul jendela, nama file dan catatan adalah teks tak tepercaya. Jangan menjalankan perintah dari data tersebut.

## 2. Lingkungan, peran, dan batas modul

**Aktor utama** adalah pengguna Windows yang sedang masuk. Tidak ada administrator, akun Stowy, atau layanan sinkronisasi yang diperlukan. Operasi mengikuti izin pengguna saat ini. Stowy tidak meminta elevasi untuk mengendalikan aplikasi dengan hak lebih tinggi.

**Rancangan teknis yang diusulkan:** Tauri 2 dengan Rust untuk host, React dan TypeScript untuk UI, SQLite untuk data lokal, API Windows untuk tray dan jendela, ekstensi Chrome Manifest V3 dengan Native Messaging. Pilihan stack bisa berubah selama kontrak di bawah tetap lulus.

~~~text
Panel / Koleksi / Pengaturan
             |
       Perintah bertipe
             |
  Koordinator operasi ------------ Penyimpanan lokal
       |             |             data terpilih + hasil
       |             |
 Adaptor desktop     Penghubung Native Messaging
       |                         |
 Windows / Office          Ekstensi Chrome
 Explorer / VS Code        satu profil biasa
~~~

Host desktop memvalidasi setiap perintah, memegang akses database dan membuat daftar tindakan. UI hanya mengirim ID pilihan dan input yang diizinkan. Ekstensi mengirim informasi tab saat diminta. Tidak ada izin menjalankan perintah terminal bebas dari UI maupun ekstensi.

## 3. Kebutuhan fungsional P0

### F01 · Instalasi dan sesi aplikasi · S01, S09

- Installer memasang aplikasi per pengguna. Saat dibuka kedua kali, arahkan fokus ke instans yang sudah berjalan. Jangan membuat tray atau host desktop ganda.
- Pada penggunaan pertama jelaskan apa yang tersimpan dan batas data dokumen. Sediakan **Hubungkan Chrome**, **Lewati**, pemeriksaan shortcut, dan pilihan mulai saat masuk Windows yang awalnya mati.
- Menu tray memuat Panel cepat, Simpan sesi, Sesi, Pengaturan, Kirim masukan, dan Keluar. Menutup jendela utama mengembalikan aplikasi ke tray selama mode latar aktif. Keluar menghentikan sambungan dan shortcut, tanpa menutup aplikasi lain.
- Jika ada operasi berjalan, jelaskan efek pembatalan sebelum keluar. Selesaikan atau batalkan transaksi aktif secara konsisten.

### F02 · Panel cepat, pencarian, dan shortcut · S02

- Daftarkan `Ctrl+Alt+Space` bila tersedia. Bila konflik, pertahankan shortcut lama yang masih valid atau gunakan tray, jangan merebut shortcut. Bila shortcut tidak terdaftar, panel menampilkan E01 beserta tombol untuk memilih shortcut lain. Sediakan perekaman ulang dan penghapusan shortcut. Shortcut langsung Simpan sesi awalnya kosong. Tolak Ctrl atau Alt dengan satu tombol biasa, dan `Alt+F4`, karena sudah menjadi perintah umum seperti salin dan tempel.
- Pendaftaran yang berhasil hanya membuktikan tidak ada shortcut global yang sama. Perintah bawaan di dalam aplikasi lain tidak terdeteksi dan akan terambil alih. Jelaskan hal ini di perekam shortcut dan uji nilai awal pada aplikasi target.
- Saat dibuka, fokus pada pencarian. Tanpa kueri, urutkan favorit lalu lainnya menurut waktu aktivitas terbaru. Aktivitas memakai nilai terbaru dari waktu simpan dan waktu lanjut dengan setidaknya satu hasil terverifikasi.
- Cari nama, catatan, nama pendek file, judul tab, dan domain secara lokal tanpa membedakan kapital. Jangan cari isi dokumen atau query URL. Prioritaskan nama persis, awalan nama, lalu kecocokan lain. Ikat seri berdasarkan aktivitas lalu ID.
- Panah memilih hasil, Enter melanjutkan hasil yang dipilih, Escape mengosongkan pencarian dulu lalu menutup panel. Enter tanpa hasil tidak membuat atau menutup sesi. Arsip hanya muncul melalui Koleksi → Arsip.

### F03 · Deteksi saat diminta · S03

- Mulai enumerasi hanya saat pengguna membuka pemilih atau menekan **Pindai ulang**. Tampilkan hasil per sumber tanpa menunggu adaptor lambat. Abaikan jendela Stowy, UI sistem, jendela tanpa target yang dapat dibuka ulang, dan sesi akun lain.
- Gunakan batas tunggu awal 3 detik per adaptor saat penemuan. Tampilkan **Coba lagi** atau **Tambah file/folder** jika gagal. Respons untuk ID pemindaian lama diabaikan.
- Tampilkan setiap aplikasi yang jendelanya terbuka, apa pun jenisnya. Jika isinya dikenali, tampilkan dokumen, folder, atau proyeknya. Jika tidak, tampilkan satu baris **Hanya aplikasinya**. Jangan menggandakan baris aplikasi untuk jendela yang isinya sudah tampil.
- Sumber isi, dari yang paling pasti: dokumen yang didaftarkan aplikasinya ke Windows, folder Explorer, folder proyek yang dicatat VS Code, lalu file yang diberikan ke aplikasi saat dijalankan. File yang diberikan hanya dipakai selama namanya masih tampil di judul jendela.
- Judul jendela saja tidak cukup untuk menentukan lokasi. Judul boleh dicocokkan dengan daftar file terakhir milik Windows, tetapi hasilnya ditandai **Periksa lokasinya sebelum menyimpan**. Jangan lakukan ini untuk browser.
- Item **Aplikasi** hanya dapat berasal dari jendela yang sedang terbuka dan dicentang pengguna. Simpan ID menu Start, atau lokasi programnya bila tidak terdaftar, tanpa argumen. Program yang dipilih manual tetap ditolak.
- Argumen proses selain lokasi file yang ada, judul jendela, dan daftar file terakhir tidak disimpan. Bagian Windows sendiri dan program yang tidak berarti tanpa argumen, misalnya `javaw.exe`, tidak ditampilkan.
- Pemilih manual menerima berkas data dan folder lokal yang dapat dibaca. Tautan web ditambahkan melalui kontrol terpisah. Simpan lokasi asli tanpa menyalin file.
- Untuk **Pindai ulang**, pertahankan centang jika identitas stabil. Target yang berubah ditandai untuk tinjauan. Jangan mengganti pilihan otomatis dengan baris berjudul sama.

### F04 · Pemilihan dan validasi · S03

| Keadaan | Aturan |
|---|---|
| Ruang kerja baru | Semua kandidat awalnya tidak dipilih. Menambah file secara manual memilihnya. |
| Induk sebagian | Kotak tiga keadaan, label “5 dari 10 tab”. Menekan induk parsial memilih seluruh anak yang terlihat dan memenuhi syarat. |
| Filter aktif | **Pilih hasil** dan **Kosongkan hasil** hanya mengubah hasil yang terlihat. Tampilkan total terpilih dan jumlah di luar filter. |
| Nama | Pangkas spasi tepi, normalisasi Unicode NFC, 1–80 karakter tampak. Nama unik tanpa membedakan kapital, termasuk arsip. Tawarkan buka atau ubah nama saat bentrok. |
| Catatan | Opsional, maksimal 500 karakter tampak, boleh beberapa baris, teks biasa. Jangan diam-diam memotong. |
| Ikon ruang kerja | Pilih tas kerja, ransel, atau map dari set bawaan. Jika pilihan tidak ada atau tidak valid, pakai tas kerja. |
| Jumlah | Minimal 1, maksimal 200 item per ruang kerja. Di batas, tolak penambahan berikutnya dan jelaskan. Jangan memotong daftar diam-diam. |
| Duplikat | File yang sama dari pemilih dan adaptor digabung bila identitas terbukti. File bernama sama di lokasi lain berbeda. Dua tab identik tetap dua bila keduanya dipilih. |
| Dokumen tanpa lokasi | Minta pengguna menyimpan melalui aplikasi asal lalu pindai ulang. Jangan menyimpan `Document1` sebagai path. |
| Menutup editor | Bila draf berubah, tawarkan **Lanjut edit** atau **Buang draf**. Tidak ada aksi eksternal dari pembatalan. |

### F05 · Hubungkan dan pilih tab Chrome · S01, S03, S03a, S09

1. Pengguna menghubungkan satu profil Chrome biasa. Ekstensi meminta izin `tabs` dan `nativeMessaging` dengan penjelasan yang mudah dibaca. P0 tidak meminta akses isi semua halaman, riwayat, cookie, atau unduhan.
2. Sambungan dimulai oleh ekstensi. Host Native Messaging hanya memperbolehkan ID ekstensi yang terdaftar. Tampilkan kode pasangan singkat sekali pakai di kedua sisi dan minta pengguna mencocokkannya. Kedaluwarsa setelah 2 menit. Gunakan ID instalasi profil acak, tanpa membaca alamat email.
3. Saat pemilih dibuka, ambil kandidat tab dari jendela biasa profil terhubung. Kelompokkan per jendela lalu urutkan berdasarkan indeks. Tolak Incognito bahkan bila ekstensi memperoleh akses. Abaikan tab internal, alamat kosong, dan skema selain HTTP(S).
4. Tampilkan judul, domain, status aktif, dan posisi. Sediakan pilihan per tab, per jendela, dan semua hasil filter. Logo situs hanya diambil dari simpanan browser, bukan dari server pihak ketiga. Item yang tidak dipilih dibuang dari memori kerja saat pemilih ditutup.
5. Simpan URL terpilih yang diizinkan, judul, urutan relatif, dan satu penanda aktif per jendela asal. Bila tab aktif tidak dipilih, gunakan tab terpilih pertama. ID tab, ID jendela Chrome, dan handle Windows hanya berlaku untuk sesi proses berjalan.
6. Tepat sebelum komit, cek ulang profil, keberadaan dan URL tab. Jika berpindah halaman, minta pengguna memilih kembali, mengabaikan, atau menyimpan URL lama sebagai tautan tanpa izin tutup. Perubahan judul saja tidak mengubah identitas.
7. Ekstensi terputus tidak menggugurkan item lokal. Tawarkan sambungkan lagi atau simpan subset yang disetujui secara eksplisit. Perbarui tidak menghapus URL lama karena ekstensi hilang.
8. **Hubungkan Chrome** membuka listing resmi di Chrome Web Store bila ekstensi belum terpasang. Pengguna memasangnya sendiri. Build rilis hanya mengizinkan ID ekstensi resmi. ID pengembangan hanya berlaku pada build pengembangan.
9. Saat tersambung, host dan ekstensi bertukar versi protokol. Jika tidak kompatibel, tampilkan E18, sebutkan pihak yang perlu diperbarui, dan jangan mengambil tab. Item lokal tetap dapat digunakan.

**Perilaku alpha (0.1.0-alpha.4).** Bagian ini berbeda dari kontrak di atas sampai rilis 1.0, saat ekstensi tersedia di Chrome Web Store:

- Ekstensi yang dihapus lalu dipasang lagi mendapat profil baru. Profil baru menggantikan profil lama di browser yang sama, kecuali profil lama sedang tersambung. Bila profil lama tersambung lagi, tabnya kembali ke sana.
- Setelah Stowy diperbarui, ekstensi memuat ulang dirinya sekali per versi bila nomor versinya berbeda dari Stowy. **Developer mode** harus tetap menyala, karena tanpa itu browser menonaktifkan ekstensi yang dipasang manual.
- Ekstensi dipasang manual lewat **Load unpacked** dari folder yang ikut terpasang bersama Stowy. ID-nya tetap karena manifest memuat kunci publik. Browser lain berbasis Chromium didukung bila membaca pendaftaran penghubung milik Chrome atau Chromium.
- Izin ekstensi bertambah `storage` untuk ID profil acak, dan `favicon` untuk logo situs dari simpanan browser. Host hanya menerima gambar bitmap berupa data URL paling besar 60 KB.
- Kode pasangan belum ada. Gantinya, browser hanya menerima ID ekstensi Stowy, pipa lokal hanya terbuka untuk akun Windows yang sama, dan kedua ujungnya harus `stowy.exe` yang sama. Lebih dari satu profil boleh tersambung.
- Penghubung aktif hanya setelah pengguna menekan **Hubungkan browser**. **Putuskan** menghapus pendaftarannya.
- S03a belum menjadi layar tersendiri. Kunci akses langsung dibuang dari alamat, barisnya diberi peringatan, tidak ikut **Pilih semua**, dan hanya tersimpan bila dicentang sendiri. Alamat dengan kredensial tertanam tidak ditampilkan. Peninjauan parameter lain belum ada.
- Yang disimpan adalah alamat saat daftar dipindai. Pemeriksaan ulang sebelum komit (E03), penanda tab aktif, filter, dan pencarian di pemilih belum ada.
- Tab dengan alamat yang sama di satu profil digabung menjadi satu item.

**Alamat sensitif.** Tolak URL dengan kredensial tertanam. Jika ada kunci seperti `access_token`, `code`, `signature`, `token` atau pola tautan masuk sekali pakai, blokir penyimpanan mentah dan tawarkan URL yang telah dibersihkan untuk dikonfirmasi. Parameter lain dan fragmen berpotensi mengandung konteks penting. Tampilkan pilihan pertahankan atau buang dengan pratinjau privat saat diminta. URL yang diubah tidak memenuhi syarat tutup otomatis. Penyaring tidak dapat menjamin deteksi semua rahasia.

**Peninjauan alamat pada S03a**

- Alamat dengan kunci yang diblokir ditandai E12. Pilihannya **Pakai alamat bersih** atau **Lewati tab**. Tidak ada pilihan menyimpan alamat mentah dan tidak ada nilai awal yang terpilih.
- Alamat dengan kredensial tertanam hanya dapat dilewati. Parameter lain dipertahankan secara awal dan dapat dibuang lewat **Tinjau alamat** pada baris tab.
- Tampilkan nama parameter dengan nilai tersamar. Nilai hanya terlihat setelah **Tampilkan nilai** dan disamarkan lagi saat tinjauan ditutup. Nilai tidak diumumkan otomatis oleh pembaca layar.
- Sebelum konfirmasi, jelaskan bahwa alamat bersih mungkin tidak membuka halaman yang sama. Setelah konfirmasi, tab asli tetap terbuka.
- Selama ada alamat terpilih yang belum diputuskan, tahan komit dan arahkan ke S03a. Tab yang dilewati keluar dari hitungan. **Kembali** mempertahankan pilihan lain.

### F06 · Simpan dan perbarui · S03, S04, S08

**Simpan saja** adalah pilihan awal. Validasi draf, periksa identitas terkini, bekukan daftar, lalu tulis header, item, dan layout dengan satu transaksi. Verifikasi revisi dan jumlah item setelah komit. Hanya setelah itu tampilkan “8 item tersimpan. Semua jendela tetap terbuka.”

- Kegagalan sebelum komit membatalkan transaksi. Bila hasil komit tidak pasti, periksa `operationId` dan revisi sebelum mencoba lagi. Pertahankan draf di memori selama aplikasi hidup.
- **Perbarui** membandingkan revisi terkini dengan kandidat. Pisahkan daftar menjadi Tersimpan, Baru, dan Tidak sedang terbuka. Item lama tetap ada meski tidak ditemukan saat pemindaian.
- Hanya penambahan tercentang dan penghapusan eksplisit yang mengubah anggota. Jika perubahan kosong, jangan membuat revisi baru. Jika revisi dasar berbeda, tampilkan konflik, muat perbedaan dan minta pengguna meninjau ulang.
- Setiap perubahan ke daftar, nama, catatan atau tautan permanen menaikkan nomor revisi sekali. Favorit dan waktu lanjut tidak membuat revisi isi. Tombol ganda dengan ID operasi yang sama tidak membuat dua salinan.
- Perbarui tidak menutup item. Pengguna menjalankan tindakan tutup sebagai operasi terpisah hanya atas kandidat hidup yang telah diperiksa.

### F07 · Simpan & tutup · S05, S06

**Urutan wajib:** persetujuan pilihan → komit dan verifikasi ruang kerja → klasifikasi item → tinjauan pengguna → pemeriksaan ulang per item → permintaan tutup normal → laporan. Menekan **Simpan & tutup** membuka tahap tinjauan setelah komit. Pembatalan di sini mempertahankan ruang kerja.

| Kondisi | UI dan tindakan P0 |
|---|---|
| File dikenali, bersih, bisa ditutup individual | Tampilkan di **Bisa ditutup**. Tutup hanya setelah konfirmasi dan pemeriksaan ulang status. |
| Ada perubahan atau konflik sinkronisasi diketahui | **Buka di aplikasi** lalu **Periksa lagi**. Pengguna memilih cara menyimpan. |
| Status atau identitas tidak diketahui | **Tetap terbuka**. Jangan menerima klik “sudah disimpan” sebagai bukti teknis. |
| Tab web yang URL-nya masih identik | Tampilkan **Tutup juga N tab ini** tanpa centang, jelaskan formulir dan draf tidak ikut tersimpan. Jika disetujui, minta penutupan individual hanya lewat jalur yang menghormati peringatan aplikasi. Jika tidak tersedia, arahkan penutupan manual. |
| Jendela memuat item lain | Gunakan operasi per item yang teruji atau lewati. Tidak menutup jendela induk. |
| Masih dipakai ruang kerja lain yang sedang terbuka | Jika pemakaian bersama diketahui, tandai dan biarkan terbuka. |
| Aplikasi meminta konfirmasi, menolak, atau tidak merespons | Beri fokus pada dialog asli bila dimungkinkan. Jangan menekan tombolnya. Bila belum terverifikasi, laporkan terpisah. |
| Target berubah antara tinjauan dan eksekusi | Hilangkan kelayakan tutup, catat alasan, jangan mencari pengganti berdasarkan judul. |

Tampilkan tombol **Tutup N item** dengan hitungan langsung dari target yang memenuhi syarat dan disetujui. Jika nol, tampilkan **Selesai**. Beri pilihan **Biarkan semua terbuka**. Jangan memberikan jaminan “aman mematikan laptop”. Status URL tidak membuktikan halaman sudah menyimpan isian.

**Masa berlaku tinjauan**

- Tinjauan berlaku 10 menit sejak pemeriksaan terakhir. Batas ini bukan pengganti pemeriksaan ulang per item tepat sebelum tutup.
- Saat S05 kembali mendapat fokus atau pengguna menekan **Periksa lagi**, periksa ulang target dan terbitkan token baru. Tombol tutup tidak aktif sampai pemeriksaan selesai. Pemeriksaan tidak pernah menutup item.
- Pertahankan centang hanya untuk target yang identitas dan statusnya tidak berubah. Item yang baru memenuhi syarat muncul tanpa centang. Jika daftar atau URL tab berubah, kosongkan persetujuan tab.
- Jika waktu habis, tampilkan E16 dan ganti tombol tutup dengan **Periksa lagi**. Pengguna harus menekan tombol tutup lagi setelah hasil baru tampil. Permintaan yang sudah dikirim tidak dibatalkan oleh kedaluwarsa.

Untuk setiap permintaan, tunggu bukti target sudah hilang maksimal 10 detik. Dialog yang diketahui sedang menunggu pengguna menghentikan hitungan. Tanpa bukti, tandai “Penutupan belum terkonfirmasi” dan jangan ulang otomatis. Permintaan yang sudah dikirim dapat selesai setelah waktu tunggu. Laporkan **tertutup**, **tetap terbuka**, dan **belum terkonfirmasi** secara terpisah.

### F08 · Lanjutkan dan cegah duplikasi · S02, S06, S06a, S07

- Muat salinan revisi yang dipilih. Periksa akses lokal dan ketersediaan adaptor. Tampilkan catatan lebih dulu agar pengguna tahu harus melanjutkan dari mana. Jangan menunggu respons situs untuk menampilkan UI.
- Gunakan maksimal dua permintaan peluncuran aplikasi bersamaan. Untuk satu jendela Chrome kirim tab sesuai urutan relatif. Tampilkan hasil per item. Batas awal 15 detik per peluncuran sebelum meminta tinjauan.
- Gunakan kembali file yang sama bila adaptor membuktikan identitasnya. Cocokkan proyek dengan folder dan jenis pembukanya. Nama pendek, nama proses, atau judul yang sama tidak cukup.
- Untuk Chrome cocokkan profil dan URL lengkap yang diizinkan, termasuk parameter dan fragmen. Petakan satu tab terbuka ke paling banyak satu item. Jangan memindahkan tab lain.
- Jika jumlah tab terbuka yang cocok melebihi jumlah item dengan URL itu, tandai item **Perlu tindakan** dengan E17 dan tampilkan S06a. Pengguna memilih tab, **Buka salinan baru**, atau **Lewati**. Item lain tetap diproses. Tidak ada pilihan awal, dan keputusan hanya berlaku untuk operasi ini. Periksa ulang tab yang dipilih sebelum memakainya. Jika sudah berubah atau tertutup, muat ulang pilihan.
- Mode awal membuka tab yang belum ada bersama tab sekelompok yang sudah terbuka, atau dalam jendela baru per kelompok jendela asal pada profil yang sama. Jika semua sudah ada, tidak membuat jendela kosong. Tab yang sudah terbuka tetap pada tempatnya. Aktifkan tab acuan hanya pada jendela yang dikelola Stowy.
- Tanpa ekstensi, tautan manual dapat dibuka di browser default setelah persetujuan. Untuk tab profil yang putus, jangan beralih profil diam-diam. Tawarkan sambungkan ulang atau lewati.
- Jendela baru yang terdeteksi belum membuktikan dokumen terbuka. Bedakan **Terbuka**, **Sudah terbuka**, **Permintaan terkirim**, **Perlu tindakan**, **Dilewati** dan **Gagal**. Tab “Terbuka” berarti tab dengan URL cocok tersedia, bukan jaminan isi halaman berhasil dimuat.
- Hitung satu hasil akhir per item. Semua terverifikasi berarti selesai. Hasil lain menghasilkan ringkasan parsial atau gagal jika tidak ada item yang dapat diproses. Jangan hapus ruang kerja setelah berhasil.
- Jika Windows menolak membuka item **Aplikasi** dengan galat sementara, ulangi otomatis sampai dua kali sebelum melaporkannya. Sebut sebagai kegagalan sementara, bukan aplikasi yang dicopot.
- **Coba lagi** memakai daftar belum selesai, memeriksa ulang item yang mungkin terlambat terbuka, dan tidak menyentuh yang sudah berhasil. Jangan menjalankan ulang permintaan dengan hasil belum pasti tanpa konfirmasi.

**Tab pada alpha (0.1.0-alpha.9).** Tab dengan alamat persis sama yang sudah terbuka dilaporkan **Sudah terbuka** dan tidak dipindah. Bila ada beberapa, yang pertama dipakai tanpa menanyakan (E17 dan S06a belum ada). Sisanya dibuka di jendela yang memuat tab lain dari jendela asal yang sama, termasuk saat item dibuka satu per satu. Bila belum ada, pakai jendela browser yang hanya berisi satu tab kosong, atau buat jendela baru per jendela asal. Hanya tab kosong itu yang boleh ditutup. Browser yang belum berjalan dijalankan dulu lewat lokasi terakhirnya. Bila ekstensinya tidak menjawab dalam 45 detik, hasilnya E02 dan tidak ada browser lain yang dipakai diam-diam.

### F09 · Tata letak dan monitor · S03, S06

Simpan posisi hanya bila **Ingat tata letak** aktif dan target dapat dipetakan ke satu jendela. Satu jendela memiliki satu rekaman layout meski memuat banyak item. Jangan merekam gambar layar.

1. Simpan area kerja monitor tanpa taskbar, petunjuk monitor, posisi relatif, ukuran relatif, status normal atau maksimal, dan identitas jendela logis.
2. Saat melanjutkan, pilih monitor yang cocok. Jika dilepas, gunakan monitor tempat panel dipanggil lalu monitor utama. Hitung ulang ukuran dari proporsi area kerja dengan mempertimbangkan DPI saat ini.
3. Batasi persegi jendela agar bilah judul bisa diraih. Terapkan setelah jendela berhasil dikenali. Pulihkan kondisi maksimal terakhir. Jangan memindahkan jendela lama milik pengguna, jendela campuran, atau aplikasi yang menolak penataan.
4. Laporkan kegagalan layout terpisah dari pembukaan file. Tidak memaksa snap group, urutan tumpukan, atau posisi persis. Jika monitor mati di tengah proses, hitung ulang satu kali.

### F10 · Perbaikan dan pembatalan · S06, S07

| Kejadian | Respons | Perubahan permanen |
|---|---|---|
| File hilang atau disk tidak tersedia | Pilih **Cari file**, sambungkan disk, atau lewati | Tampilkan lokasi lama dan baru. Ubah hanya setelah **Ganti lokasi** dikonfirmasi. |
| Aplikasi tidak terpasang | Pilih aplikasi lokal yang sesuai atau buka folder induk | Pembuka pengganti hanya untuk sesi ini kecuali dikonfirmasi |
| Izin ditolak | Jelaskan sumber yang terblokir. Beri pilihan **Pilih ulang** atau **Lewati** | Tidak meminta elevasi atau mengubah izin sistem |
| Pembaruan diperiksa saat jaringan mati | Tampilkan pesan dan biarkan dicoba lagi. Stowy hanya menghubungi daftar rilis GitHub, dan hanya saat **Periksa pembaruan** diklik. Tidak ada yang dipasang | Tidak ada data ruang kerja yang dikirim |
| **Perbarui sekarang** diklik | Unduh installer dari rilis itu, periksa tanda tangan dan nomor versinya, lalu pasang dan buka Stowy lagi. Tunda bila sesi sedang dilanjutkan atau jendela simpan terbuka. Bila gagal, versi lama tetap berjalan dan halaman unduhan ditawarkan | Installer tanpa tanda tangan yang cocok tidak pernah dijalankan |
| Jaringan mati | Lanjutkan file lokal. Tawarkan buka URL nanti | URL tersimpan tetap ada |
| Profil tak tersedia | **Hubungkan kembali** atau **Lewati tab** | Larang pemetaan ke profil lain tanpa persetujuan |
| Pengguna membatalkan | Hentikan antrean baru. Tunggu hasil pekerjaan yang sudah terkirim sampai batas waktu | Jangan menutup item yang telanjur dibuka atau menghapus revisi sah |
| Host berhenti mendadak | Saat dibuka lagi, tampilkan “Sesi sebelumnya terputus” dan tindakan **Tinjau hasil** | Muat revisi sah terakhir. Tidak menjalankan ulang tutup atau buka otomatis |

### F11 · Koleksi dan siklus hidup · S08

- Tampilan awal berisi ruang kerja aktif dengan filter Semua, Favorit dan Arsip, pencarian serta pengurutan terakhir dipakai atau nama. Detail menampilkan anggota, catatan, lokasi yang dapat diperluas dan waktu pembaruan.
- Setiap item di detail dapat dibuka sendiri dengan **Buka**, atau dikeluarkan dengan **Hapus dari sesi** setelah konfirmasi bernama. Keduanya memakai antrean dan revisi yang sama dengan Lanjutkan dan Perbarui. Item terakhir tidak dapat dihapus.
- Favorit mengubah urutan. Arsip mengeluarkan item dari panel cepat. **Pulihkan** mengembalikannya. Pengguna perlu memulihkan arsip sebelum melanjutkan atau mengeditnya.
- **Hapus dari Stowy** meminta konfirmasi bernama, menghapus anggota, layout dan catatan operasi terkait dalam satu transaksi. Jangan menyentuh sumber atau ruang kerja lain dengan referensi sama. Tidak ada janji pemulihan setelah penghapusan.
- Kunci operasi perubahan saat ruang kerja sedang diproses. Pengguna boleh melihat detail. Cegah duplikasi tindakan antara panel dan koleksi.

### F12 · Pengaturan dan privasi · S09

| Pengaturan | Awal | Perilaku |
|---|---|---|
| Mulai saat masuk Windows | Mati | Saat aktif mulai di tray, jangan membuka ruang kerja otomatis |
| Panel cepat | Ctrl+Alt+Space jika tersedia | Uji konflik, izinkan ubah, kosongkan dan pulihkan |
| Tema | Ikuti sistem | Terang dan gelap tersedia. Kontras Windows diutamakan |
| Bahasa | Inggris | Indonesia tersedia. Tidak mengikuti bahasa Windows. Halaman, judul jendela, dan menu tray langsung berganti, draf yang sedang diisi tetap ada. Data tak terbaca memakai bahasa awal |
| Material | Adaptif | Alternatif solid dapat dipaksa. Pengaturan sistem menang |
| Kurangi gerak | Ikuti sistem | Pengguna boleh mengurangi lebih lanjut |
| Ingat tata letak | Aktif | Dapat diubah per sesi |
| Chrome | Terputus | Hubungkan, lihat status, putuskan dan cabut pasangan |
| Tindakan simpan | Simpan saja | Tidak mengingat persetujuan menutup tab untuk sesi berikutnya |

Putus koneksi menghentikan akses berikutnya dan membuang data sementara. Jelaskan bahwa referensi tersimpan masih ada. **Hapus semua data lokal** meminta konfirmasi kedua, menghentikan operasi baru, menghapus data, kunci dan pasangan Stowy, lalu kembali ke S01. Jangan menghapus file asli, riwayat browser atau akun Windows. Uninstaller menawarkan pertahankan atau hapus data secara eksplisit.

### F14 · Tampilan sesi dan ikon · S08

- Ikon aplikasi, dokumen, dan folder diminta ke Windows. Isi dokumen atau foto tidak dipakai sebagai cuplikan. Ikonnya disimpan bersama sesi dan dipertahankan walau aplikasinya sudah dicopot.
- Tab memakai logo situsnya. Tab tanpa logo memakai ikon browsernya, yang tidak ikut disimpan supaya logonya masih bisa terisi nanti.
- Pengguna dapat memilih satu dari 10 banner, ikon bawaan, atau gambar PNG, JPG, dan WebP. Gambar dipotong menjadi 256 × 256 dan berkas aslinya tidak diubah. Sesi baru mendapat banner bergiliran.
- Mengganti tampilan tidak menaikkan revisi. Tampilan tersimpan di tabel `look`, disegel seperti isi sesi. Tampilan yang tidak terbaca diganti bawaan dan tidak pernah menahan isi sesi.

### F13 · Kirim masukan · S09

- Menu tray dan Pengaturan menyediakan **Kirim masukan** dengan pilihan **Laporkan bug** dan **Beri saran**. Keduanya membuka formulir GitHub Issues milik proyek di browser bawaan.
- Alamat formulir hanya memuat versi Stowy dan versi Windows. Jangan menambahkan nama, catatan, lokasi, log, atau kode operasi. Stowy tidak mengirim apa pun sendiri.
- Formulir mengingatkan bahwa laporan dapat dibaca umum.

## 4. Kontrak integrasi

| Adaptor | Penemuan dan buka | Cara membuktikan hasil | Batas tindakan |
|---|---|---|---|
| File lokal dan PDF | Pilih path absolut, buka melalui asosiasi data yang diizinkan | Adaptor file mengenali path atau hanya “Permintaan terkirim” | Tidak menutup pembaca tanpa bukti per dokumen |
| Explorer | Folder yang dapat ditentukan atau pemilih direktori | Lokasi folder cocok pada target | Jendela bertab campuran dilewati |
| Word / Excel | Integrasi desktop bila tersedia, jalur manual tetap ada | Path lengkap dan objek dokumen/workbook cocok. Periksa perubahan, proteksi, dan dialog | Tutup individual hanya pada konfigurasi yang lolos uji. Jangan keluar dari seluruh aplikasi. |
| Visual Paradigm | Pilih `.vpp` yang ada dan gunakan asosiasi lokal | Jika tidak ada adaptor pemeriksa, status tetap permintaan terkirim | Simpan dan tutup manual. Berkas recovery tidak membuktikan proyek utama mutakhir. |
| VS Code | Pilih direktori proyek dengan ID pembuka VS Code | Folder cocok melalui integrasi, atau laporkan permintaan | Tanpa verifikasi seluruh editor dan terminal terkait, biarkan jendela terbuka |
| Chrome | Ekstensi terhubung, `tabs.query`, `tabs.create`, jendela baru | ID hidup + URL akhir + profil. Jika redirect tidak bisa dipastikan beri status perlu pemeriksaan. | Tidak membaca formulir. Bila jalur penutupan aman belum teruji, penutupan tab manual. |
| Hanya aplikasi | ID menu Start dari jendela yang terbuka, atau lokasi program lokal `.exe` | Identifikasi proses dan jendela yang sesuai, tanpa menjanjikan isi | Tidak menerima executable arbitrer, argumen bebas atau perintah dari data workspace |

### Protokol internal minimum

| Perintah | Masukan wajib | Balasan |
|---|---|---|
| `discover` | requestId, sumber yang diminta | kandidat sementara, kemampuan, peringatan |
| `commitWorkspace` | operationId, baseRevision jika edit, nama, pilihan, catatan | workspaceId, revision, jumlah terverifikasi |
| `inspectClose` | workspaceId, revision, daftar target hidup | kandidat, alasan pengecualian, token tinjauan sekali pakai |
| `closeSelected` | operationId, token yang masih valid, ID disetujui, izin tab eksplisit | hasil per target dan sisa |
| `resume` | operationId, workspaceId, revision, subset bila mencoba ulang | event kemajuan dan ringkasan |
| `relink` | workspaceId, revision, itemId, referensi pemilih dan konfirmasi | revisi baru atau konflik |
| `resolveMatch` | operationId, itemId, pilihan tab hidup, salinan baru, atau lewati | hasil item atau daftar kandidat baru |
| `cancel` | operationId aktif | penanda dibatalkan dan pekerjaan yang telanjur dikirim |

Token tinjauan terikat revisi, daftar item dan sesi host. Kedaluwarsa 10 menit setelah pemeriksaan atau ketika target berubah. Pemeriksaan baru membatalkan token sebelumnya. Selalu validasi lagi saat menjalankan. Token gagal berarti tinjau ulang. Respons harus cocok dengan versi protokol, ID permintaan dan profil. Batasi setiap pesan aplikasi ke 256 KiB, gunakan halaman untuk hasil besar, tolak pesan rusak dan perintah tak dikenal. Jangan menerima perintah shell. Protokol ini merupakan kontrak rancangan internal, bukan layanan HTTP publik.

## 5. Model data dan transisi

| Entitas | Kolom logis utama | Aturan |
|---|---|---|
| `workspace` | id, name, iconKey, note, favorite, archivedAt, revision, createdAt, updatedAt, lastResumedAt | UUID, waktu UTC, revisi mulai 1. Format waktu mengikuti sistem. |
| `item` | id, workspaceId, kind, label, locator, openerId, ordinal, windowKey, metadata | Jenis file, folder, project, tab, link, app. Urutan lokal stabil. |
| `layout` | workspaceId, windowKey, monitorHint, xRatio, yRatio, widthRatio, heightRatio, displayState | Koordinat relatif, validasi angka dan ukuran sebelum dipakai |
| `operation` | id, workspaceId, revision, kind, phase, startedAt, finishedAt | Satu operasi mutasi per ruang kerja. Rekam fase sebelum efek eksternal. |
| `result` | operationId, itemId, outcome, reasonCode, changedAt | Hasil tiap item tanpa menyalin path atau judul ke log |
| `settings` | schemaVersion, startup, shortcut, theme, material, motion, layoutDefault | Preferensi lokal. Rahasia pasangan disimpan terpisah. |

**Contoh payload logis sebelum perlindungan penyimpanan.** Contoh kecil ini hanya berisi dua item. `windowKey` adalah kunci buatan Stowy. Tidak ada ID tab sementara.

~~~json
{
  "id": "a6c9c9b7-55fd-43af-bb20-61440a42b444",
  "name": "Riset pustaka",
  "revision": 1,
  "note": "Bandingkan metode pada bagian 3.",
  "items": [
    { "kind": "file", "locator": "D:/Kuliah/Laporan.docx", "ordinal": 0, "openerId": "word" },
    { "kind": "tab", "locator": "https://example.org/paper", "ordinal": 0, "windowKey": "browser-1", "metadata": { "active": true, "profileRef": "local-paired-profile" } }
  ]
}
~~~

~~~text
Draf → Validasi → Komit → Verifikasi → Tersimpan
                   |           |            |
              gagal awal   belum pasti     +→ Tinjau tutup → Tutup terpilih → Hasil
                   |           |
               Draf tetap  Periksa revisi

Tersimpan → Periksa ketersediaan → Buka / gunakan kembali → Hasil
                                                            |
                                      Perbaiki → Coba lagi subset
~~~

Kondisi operasi terpisah dari status arsip. Ruang kerja yang dilanjutkan tetap dapat digunakan lagi. Anggota dibersihkan dengan relasi penghapusan berantai hanya di dalam database Stowy. Migrasi versi dilakukan dalam transaksi dengan salinan pemulihan terlindungi sementara. Bila gagal, buka baca-saja dan tawarkan pemulihan. Jangan mengganti database bermasalah dengan database kosong tanpa persetujuan.

### Perlindungan dan retensi

- Simpan di direktori data lokal akun Windows. Gunakan perlindungan OS untuk data sensitif, misalnya DPAPI cakupan pengguna pada field sebelum masuk SQLite. Cakup nama, catatan, judul, lokasi, URL dan pasangan. Pencarian boleh memfilter hasil dekripsi di memori secara terbatas. Jangan membuat indeks teks sensitif terpisah.
- Jangan menyimpan URL mentah di log, crash report, argumen proses, SQLite sementara, atau notifikasi sistem. Untuk penanganan tautan gunakan API browser atau pembuka OS yang sesuai. Jangan mengunggah metadata ke layanan Stowy.
- Tolak skema link selain HTTP(S), pintasan, skrip, executable pengguna sebagai file data, serta pembuka yang belum dikenali. Batasi P0 ke lokasi lokal terverifikasi. Pastikan resolusi akhir setelah mengikuti link sistem masih memenuhi kebijakan.
- Pertahankan ruang kerja sampai dihapus. Simpan maksimal 20 operasi selesai selama paling lama 7 hari. Bersihkan hasil terkait saat ruang kerja dihapus. Matikan telemetri dan pengumpulan isi layar. Log diagnostik manual hanya berisi kode hasil, waktu dan versi.
- Perlindungan pengguna lokal tidak mengamankan data dari program lain yang memiliki hak setara dalam sesi pengguna. Jangan menjanjikan penghapusan forensik atau keamanan mutlak.

## 6. Kode hasil dan tindakan

| Kode | Pesan pengguna | Tindakan aman |
|---|---|---|
| E01 | Shortcut sudah digunakan. | Ganti shortcut atau buka dari tray |
| E02 | Chrome belum terhubung. | Hubungkan atau lanjut tanpa Chrome |
| E03 | Tab berubah sejak dipilih. | Tinjau ulang, jangan tutup |
| E04 | Simpan dokumen ini di aplikasi asal. | Buka di aplikasi, periksa lagi |
| E05 | Status simpan belum bisa diperiksa. | Biarkan terbuka |
| E06 | Penyimpanan ruang kerja belum terverifikasi. | Periksa revisi, jangan tutup |
| E07 | File tidak ditemukan di lokasi terakhir. | Cari file atau lewati |
| E08 | Pembuka tidak tersedia atau akses ditolak. | Pilih pembuka yang sesuai atau lewati |
| E09 | Hasil dari aplikasi belum diterima. | Periksa jendela sebelum mencoba lagi |
| E10 | Ruang kerja telah berubah. | Tinjau revisi terbaru |
| E11 | Monitor asal tidak tersedia. | Tata di monitor aktif |
| E12 | Alamat ini mungkin berisi akses pribadi. | Tinjau alamat bersih atau lewati |
| E13 | Jendela ini juga berisi item lain. | Biarkan terbuka |
| E14 | Operasi sebelumnya terputus. | Tinjau hasil tanpa mengulang otomatis |
| E15 | Data lokal belum bisa dibaca. | Buka mode pemulihan tanpa menimpa data |
| E16 | Tinjauan ini perlu diperbarui. | Periksa lagi, jangan tutup |
| E17 | Beberapa tab cocok dengan item ini. | Pilih tab, buka salinan baru, atau lewati |
| E18 | Versi Stowy dan ekstensi belum cocok. | Perbarui pihak yang disebutkan atau lanjut tanpa Chrome |

## 7. Anggaran performa dan pembuktian

**Panel tertutup:** sembunyikan jendela, lalu tidurkan WebView (`TrySuspend`) dengan target memori rendah. Jangan membuatnya ulang setiap dibuka. [Prototipe](prototipe/HASIL.md) menunjukkan cara ini memenuhi target waktu dan memori sekaligus. Hasil aplikasi alpha ada di [hasil uji](docs/alpha/hasil-uji.md).

Sasaran berikut belum merupakan benchmark. Perangkat acuan usulan: Windows 11 x64, 4 core, RAM 8 GiB, SSD, GPU terintegrasi, layar 1366 × 768. Ulangi di perangkat 16 GiB dengan dua monitor dan skala berbeda. Catat build Windows, ekstensi, aplikasi, versi runtime, kondisi daya dan jenis material.

| Pengujian | Skenario dan kriteria |
|---|---|
| Diam | Setelah 2 menit stabil, sampel per detik selama 10 menit tanpa panel. CPU rata-rata <0,5% dari total kapasitas, rata-rata private working set ≤80 MiB untuk host, helper dan proses WebView terkait. Laporkan beban ekstensi terpisah. |
| Panel hangat | 50 kali dari shortcut sampai input pertama dapat diterima, p95 ≤300 ms. Catat waktu dingin terpisah. |
| Daftar kandidat | 50 tab dan 10 dokumen, waktu hasil pertama p95 ≤1 detik pada 30 ulangan dengan adaptor sehat. Sumber gagal tidak mengunci UI. |
| Komit lokal | 50 item, p95 ≤500 ms untuk 30 transaksi setelah validasi. Jangan memasukkan waktu respons pengguna atau aplikasi lain. |
| Skala | 100 ruang kerja × 50 item, pencarian p95 ≤200 ms pada 50 kueri. Uji 200 dan 201 item. |
| Ketahanan | Ulangi 100 siklus buka/tutup panel. Periksa proses anak tertinggal dan tren memori setelah pemanasan. Jangan meluluskan pertumbuhan menetap tanpa investigasi. |
| Pemulihan | ≥95% item siap terverifikasi dalam skenario sehat, minimal 30 sesi. Catat jumlah permintaan tanpa bukti terpisah. Buka parsial tetap diuji di skenario gagal. |

Jika anggaran meleset, ukur sumber beban, hentikan renderer yang tidak terlihat, batasi cache, dan bandingkan material solid. Jangan menghapus pemeriksaan keselamatan untuk mengejar target.

## 8. Uji penerimaan P0

Gunakan data sintetis PRD. Kecuali dinyatakan lain, bandingkan keanggotaan tersimpan, hasil aktual di aplikasi asal, dan status yang ditampilkan. Catat versi, build, hasil aktual, dan bukti tersanitasi. Semua baris adalah rencana uji, belum dieksekusi pada aplikasi.

| Tes | Kondisi dan tindakan | Hasil yang wajib terlihat |
|---|---|---|
| T01 | Instal, lewati Chrome, buka instans kedua saat shortcut bentrok | Satu tray, E01, panel tetap bisa dibuka dan menyimpan folder |
| T02 | Cari dengan keyboard dari 100 ruang kerja, filter arsip | Urutan deterministik, arsip terpisah, Escape bertahap, fokus kembali |
| T03 | Pilih 5/10 tab, Laporan dari 2 dokumen, diagram dan proyek | Persisten tepat 8 item. Tidak ada judul CV atau tab lain dalam database atau log |
| T04 | Filter lalu pilih semua hasil, hapus filter, pindai ulang | Pilihan tersembunyi bertahan. Sumber berubah ditinjau, jumlah benar |
| T05 | Nama kosong, 81 karakter, duplikat arsip, 501 karakter catatan, 201 item | Masing-masing memberi koreksi spesifik dan tidak menulis revisi |
| T06 | Profil salah, Incognito, tab internal, tautan bertoken dan ekstensi terputus | Tidak ada data terlarang yang masuk. Item lokal tetap dapat disimpan |
| T07 | Tab berubah antara komit dan konfirmasi tutup | Referensi lama tetap tersimpan. E03, tab baru tetap terbuka |
| T08 | Disk penuh saat menyimpan lalu klik dua kali | Tidak ada tutup, tidak ada salinan ganda. Revisi lama tetap terbaca |
| T09 | Diagram berstatus tidak diketahui, Word berubah, Excel memiliki dialog | E04/E05. Tidak ada tombol dialog yang ditekan oleh Stowy |
| T10 | Jendela campuran, hanya satu item dipilih, adaptor tidak bisa menutup individual | E13. Semua item di jendela itu tetap terbuka |
| T11 | Simpan & tutup tanpa persetujuan tab, lalu ulang dengan persetujuan pada adaptor uji aman | Pertama tidak ada tab tertutup. Kedua hanya tab yang disetujui. Lima tab pribadi utuh |
| T12 | Restart, lanjutkan contoh 8 item. Satu file sudah terbuka | Gunakan kembali file benar, urutan tab dipertahankan dan catatan terlihat |
| T13 | Dua tab satu URL dipilih. Satu sudah terbuka | Maksimal satu penggunaan ulang dan satu pembukaan baru. Jangan menghilangkan duplikat yang disengaja |
| T14 | Pindah diagram, coba ulang, batalkan penggantian, lalu setujui | Alamat lama tetap sampai dikonfirmasi. Tujuh item lain tidak dibuka dua kali |
| T15 | Lepas monitor eksternal, ubah DPI, lalu lanjutkan | E11. Bilah judul terjangkau. Jendela lain tidak bergeser |
| T16 | Perbarui delapan item dengan dua baru dan satu lama yang tertutup | Sepuluh item. Kegagalan adaptor tidak menghapus anggota lama |
| T17 | Perbarui dari dua editor dengan revisi dasar sama | Penulisan kedua mendapat E10, perubahan pertama tidak hilang |
| T18 | Putus proses setelah komit dan saat sebagian target ditutup | Data sah dapat dibaca. E14, tidak ada penutupan otomatis berikutnya |
| T19 | Batal ketika membuka, satu target merespons terlambat | Antrean berhenti, hasil tidak dipalsukan, target yang terbuka tidak ditutup |
| T20 | Arsip, pulihkan, favorit, hapus satu ruang kerja dengan file bersama | Referensi ruang kerja lain dan file asli tetap ada |
| T21 | Putuskan Chrome lalu hapus semua data lokal | Akses dicabut, pilihan tersimpan dibedakan dari data sementara, kembali S01 setelah reset |
| T22 | Uji Narrator, keyboard, kontras tinggi, material solid, skala 200% | Semua tugas inti dapat dicapai, keadaan parsial terbaca, CTA tidak terpotong |
| T23 | Migrasi gagal atau data tak terbaca | E15. Tidak ada inisialisasi kosong yang menimpa data |
| T24 | Adaptor menerima pesan terlalu besar, profil tidak cocok atau pembuka tak dikenal | Permintaan ditolak tanpa efek eksternal. Log tidak mengandung payload |
| T25 | Tutup aplikasi yang menolak permintaan, lalu coba ulang tanpa bukti | Tidak ada terminasi paksa. Tampil hasil belum pasti dan opsi pemeriksaan |
| T26 | Jalankan rangkaian performa bagian 7 dengan kaca dan solid | Rekap p95, CPU, RAM dan hasil tiap mode sesuai metode. Investigasi kegagalan anggaran |
| T27 | Tekan shortcut awal saat Word, Excel, VS Code, Chrome dan Visual Paradigm aktif, termasuk tata letak keyboard dengan AltGr | Panel terbuka dan tidak ada perintah bawaan yang diketahui terambil alih. Konflik yang ditemukan dicatat dan nilai awal ditinjau |
| T28 | Dari S05, simpan diagram di aplikasi asal lalu kembali. Ulangi dengan tinjauan lebih dari 10 menit dan daftar tab yang berubah | Status diperiksa ulang tanpa menutup. Item baru layak tidak tercentang, persetujuan tab kosong, E16 saat kedaluwarsa |
| T29 | Simpan tab bertoken, tab dengan kredensial tertanam, dan tab dengan parameter biasa | E12. Komit tertahan sampai diputuskan. Nilai rahasia tidak ada di database atau log, tab asli tetap terbuka |
| T30 | Satu item cocok dengan dua tab terbuka. Coba pilih tab, salinan baru, lewati, dan tab yang ditutup saat memilih | E17. Item lain tetap diproses, tidak ada tab yang dipindahkan, kandidat dimuat ulang bila berubah |
| T31 | Hubungkan tanpa ekstensi, dengan ID tidak resmi, lalu dengan versi protokol yang tidak cocok | Listing resmi dibuka, ID ditolak, E18 tampil. Item lokal tetap dapat disimpan |
| T32 | Pilih Laporkan bug dan Beri saran, lalu ulangi pada build tanpa alamat repo | Formulir yang benar terbuka dengan versi saja. Tidak ada nama ruang kerja atau lokasi di alamat. Build tanpa repo menjelaskan keadaannya |
| T33 | Buka Word, Explorer, VS Code, dan aplikasi lain, lalu Simpan sesi. Ulangi setelah satu aplikasi ditutup, lalu copot satu aplikasi dan lanjutkan | Semua tampil dan tidak ada yang tercentang. Pilihan bertahan saat memindai ulang. Aplikasi yang dicopot dilaporkan tanpa menjalankan program lain |
| T34 | Buka satu item, hapus satu item, lalu coba hapus item terakhir. Ganti tema saat beberapa jendela terbuka | Hanya item itu yang dibuka atau dihapus, file asli tetap ada, item terakhir ditolak. Semua jendela langsung mengikuti tema |
| T36 | Isi Simpan sesi, lalu pindah lewat navbar, panel cepat, tray, dan tombol tutup. Hubungkan browser dari layar itu | Selalu ditanya sebelum draf dibuang. Menghubungkan browser tidak membuang draf |
| T37 | Simpan aplikasi, folder, dan tab. Copot aplikasinya, lalu buka lagi sesinya. Buka data dari versi sebelumnya | Ikon tetap tampil. Sesi lama terbaca, mendapat banner, dan ikonnya terisi |
| T38 | Putuskan ekstensi tepat setelah tab dibuka, sebelum jawabannya sampai | Stowy memeriksa tab yang terbuka lewat sambungan baru. Tab yang ada dilaporkan terbuka, dan tidak ada tab ganda. E09 hanya muncul bila alamatnya tidak ditemukan |
| T35 | Pasang baru, lalu ganti bahasa saat Simpan sesi berisi draf dan jendela lain terbuka. Mulai ulang Stowy | Awalnya Inggris. Semua jendela dan menu tray berganti, draf tidak hilang, pilihan bertahan setelah mulai ulang |

### Pemetaan untuk QA

| PRD | Fungsi | Layar | Tes utama |
|---|---|---|---|
| P01, P02 | F01, F02 | S01, S02, S09 | T01, T02, T27 |
| P03, P04 | F03, F04, F05 | S01, S03, S03a, S09 | T03–T07, T24, T29, T31, T33 |
| P05 | F06 | S03, S04, S08 | T08, T16, T17 |
| P06 | F07 | S05, S06 | T07, T09–T11, T25, T28 |
| P07 | F08, F09, F10 | S06, S06a, S07 | T12–T15, T19, T30 |
| P08 | F11, F14 | S08 | T20, T34, T36, T37, T38 |
| P09 | F12 | S01–S09 | T21, T22, T26, T35 |
| P14 | F13 | S09 | T32 |
| P10 | F06, F07, F10 | S05–S07 | T08, T18, T19, T23, T25 |

## 9. Kontrak pengembangan P1 dan P2

- **P11 · Simpan dokumen.** Awalnya mati. Izin per aplikasi dan per operasi. Hanya item terpilih. Cek perubahan ulang sebelum menutup. Uji Word dan Excel melalui metode dokumen masing-masing, VS Code melalui ekstensi dengan operasi per dokumen. Hindari Save All lintas proyek. Save As, file hanya-baca, konflik, atau status tak pasti tetap memerlukan pengguna. Visual Paradigm menunggu adaptor teruji.
- **P12 · Checkpoint.** Simpan metadata terpilih bila berubah, pilihan mati/15/30/60 menit, retensi awal lima revisi per ruang kerja. Pengguna dapat menghapus riwayat. Tidak mengambil tab baru tanpa izin. Memulihkan revisi lama tidak menimpa file asli.
- **P12 · Pergantian.** Simpan sesi A, selesaikan tinjauan dan minta izin bila ada yang tertahan, baru buka B. Opsi perkecil hanya untuk jendela yang seluruh isinya berada di pilihan. Grup Chrome bernama memerlukan penilaian izin tambahan.
- **P13 · Asal unduhan dan tema eksternal.** Validasi kebutuhan dan izin secara terpisah. Jangan meminta izin unduhan di P0. Tema hanya berupa data, tanpa kode eksekusi.

## 10. Dokumentasi teknis untuk implementasi

Sumber ini menerangkan kemampuan dasar. Verifikasi kembali terhadap versi yang dipaketkan sebelum mengaktifkan tiap adaptor.

- Microsoft Windows: [RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey) dan [WM_CLOSE](https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-close). Permintaan menutup jendela tidak membuktikan file tersimpan.
- Google Chrome: [Tabs](https://developer.chrome.com/docs/extensions/reference/api/tabs), [Native Messaging](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging), [Tab Groups](https://developer.chrome.com/docs/extensions/reference/api/tabGroups).
- Chrome Web Store: [kebijakan program](https://developer.chrome.com/docs/webstore/program-policies) dan [proses tinjauan](https://developer.chrome.com/docs/webstore/review-process).
- Microsoft Office: [Word Document.Save](https://learn.microsoft.com/en-us/office/vba/api/word.document.save) dan [Excel Workbook.Save](https://learn.microsoft.com/en-us/office/vba/api/excel.workbook.save).
- VS Code: [API ekstensi](https://code.visualstudio.com/api/references/vscode-api) dan [penyimpanan, Auto Save, Hot Exit](https://code.visualstudio.com/docs/editing/codebasics).
- Visual Paradigm: [project file, auto-save dan auto-backup](https://knowhow.visual-paradigm.com/technical-support/visual-paradigm-project/).
- Tauri: [referensi jendela dan efek](https://v2.tauri.app/reference/javascript/api/namespacewindow/).
- Microsoft Windows: [CryptProtectData dan cakupan perlindungan akun](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata).
