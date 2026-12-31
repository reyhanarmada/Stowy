# Stowy · Product Requirements Document

**Versi 1.19 · 31 Desember 2026 · Usulan rilis pertama untuk Windows 11 x64**  
Pemilik keputusan produk: pengelola proyek. Pembaca: desain, engineering, QA, kontributor open source. Dokumen ini mendefinisikan produk yang akan dibuat. Angka keberhasilan dan performa masih berupa sasaran.

[Spesifikasi fungsional](FRD.md) · [Panduan desain](design.md)

> Selesai bekerja hari ini, simpan hanya yang perlu dilanjutkan. Besok, buka kembali pilihan itu beserta catatan terakhir, tanpa mencari ulang satu per satu.

## 1. Keputusan produk

Stowy adalah utilitas desktop yang menyimpan **ruang kerja** berisi referensi file, folder, proyek, tab Chrome, tata letak jendela yang dikenali, dan catatan pengguna. Pengguna bisa mengambil sebagian dari hal yang sedang terbuka, menyimpannya, lalu melanjutkan pekerjaan setelah berganti tugas atau menyalakan ulang komputer.

Contoh pembeda yang harus terlihat dalam demo pertama: dari sepuluh tab Chrome dan dua dokumen Word yang sedang terbuka, pengguna memilih lima tab dan satu dokumen. Saat dilanjutkan, Stowy hanya menangani enam item itu. Dokumen lain dan lima tab pribadi tetap menjadi urusan pengguna.

| Keputusan | Alasan |
|---|---|
| Satu nama produk, **Stowy** | Ide tas dipakai sebagai penanda visual ruang kerja. Nama tetap sama di installer, ekstensi, dan dokumentasi. |
| Windows 11 x64, installer per pengguna `.exe` | Batas pengujian awal yang jelas untuk jendela, shortcut, integrasi aplikasi, dan efek kaca. |
| Aplikasi lokal, gratis, sumber terbuka tanpa akun | Judul tab, lokasi dokumen, dan catatan bisa bersifat pribadi. Tidak perlu layanan Stowy untuk menyimpan atau melanjutkan sesi. |
| Ekstensi Chrome opsional | Tanpa ekstensi, dokumen dan folder tetap berguna. Tab dapat ditambahkan sebagai tautan manual. |
| Simpan saja sebagai tindakan awal | Memisahkan penyimpanan referensi dari tindakan menutup atau menulis file. |
| Desain hangat dengan maskot rubah, gradasi terpusat, dan kaca selektif | Produk mudah dikenali. Pilihan item dan informasi berisiko selalu mudah dibaca. |

## 2. Masalah dan bukti yang perlu dicari

Saat pekerjaan terputus, orang perlu mengingat **apa yang dibuka**, **bagian mana yang relevan**, serta **apa langkah berikutnya**. Menyimpan semua tab berpotensi membawa urusan pribadi. Menutup semuanya menambah waktu mencari ulang. Membiarkan jendela hidup selama berhari-hari membuat perpindahan tugas sulit dikelola.

Pengamatan di atas berasal dari skenario awal produk. Frekuensi masalah, kesediaan memasang ekstensi, dan penghematan waktu belum divalidasi pada populasi pengguna.

| Perilaku saat ini | Kapan sudah cukup | Kapan Stowy layak dipilih |
|---|---|---|
| Hibernasi atau desktop virtual | Akan kembali ke keseluruhan susunan aplikasi yang sama | Ingin menyimpan sebagian pekerjaan dan membiarkan pekerjaan lain berjalan |
| Bookmark atau grup tab | Seluruh bahan ada di browser | Ada dokumen lokal, proyek, dan catatan yang perlu dipulihkan bersama |
| PowerToys Workspaces | Sering meluncurkan tata letak aplikasi yang sudah dikonfigurasi | Perlu memilih item yang sedang dikerjakan, memperbarui isinya, dan mengetahui apa yang belum pulih |
| Folder proyek biasa | Bahan sudah terpusat di satu direktori | Referensi tersebar di beberapa lokasi dan situs, sebagian dipakai di lebih dari satu tugas |

Perbandingan ini menjelaskan alasan penggunaan, bukan klaim bahwa pesaing tidak mendukung fungsi tertentu. Lihat [dokumentasi Workspaces dari Microsoft](https://learn.microsoft.com/en-us/windows/powertoys/workspaces).

## 3. Pengguna dan kebutuhan

| Pengguna berdasarkan perilaku | Momen pemicu | Hasil yang diharapkan |
|---|---|---|
| Penulis laporan atau mahasiswa | Harus berhenti di tengah riset untuk mengikuti kelas | Kembali ke laporan, jurnal yang dipilih, dan catatan paragraf berikutnya |
| Staf administrasi yang menangani beberapa pekerjaan | Permintaan mendadak saat dua workbook dan beberapa portal terbuka | Memisahkan pekerjaan tanpa ikut menutup workbook lain |
| Pengembang atau analis sistem | Beralih dari editor ke pembahasan diagram | Membuka kembali folder VS Code, proyek Visual Paradigm, dan dokumentasi teknis |
| Pekerja dengan laptop berdaya terbatas | Ingin mengurangi jumlah jendela yang aktif | Menutup item yang sudah diperiksa tanpa kehilangan suntingan |

**Pekerjaan inti pengguna:** “Saat saya harus beralih tugas, saya ingin menyimpan bahan yang masih saya butuhkan agar besok saya tahu harus membuka apa dan mulai dari mana.”

### Pertanyaan yang harus dijawab oleh antarmuka

1. Apa saja yang masuk ke ruang kerja ini?
2. Apakah isi dokumen saya sudah benar-benar tersimpan?
3. Apa yang akan tetap terbuka setelah saya menekan tombol ini?
4. Saat saya kembali, item mana yang sudah tersedia dan mana yang perlu diperbaiki?

## 4. Sasaran dan batas

| ID | Sasaran | Bukti minimum sebelum rilis |
|---|---|---|
| G1 | Mengurangi waktu menyiapkan ulang pekerjaan | Perbandingan tugas manual dan Lanjutkan pada perangkat yang sama |
| G2 | Memberi kendali sampai tingkat tab dan dokumen | Pengujian dengan item pribadi, judul sama, dan jendela campuran |
| G3 | Mencegah kehilangan suntingan akibat Stowy | Uji status tidak diketahui, belum disimpan, simpan gagal, dan interupsi |
| G4 | Menjaga sesi tetap berguna setelah restart atau perubahan lingkungan | Uji pemulihan sebagian, file pindah, monitor dilepas, dan ekstensi putus |
| G5 | Tetap ringan, privat, dan mudah diakses | Pengukuran saat diam, audit jejak data, serta pengujian keyboard, kontras, dan pembaca layar |

**Di luar janji rilis pertama:** salinan file atau versi isinya, pemulihan RAM, jaminan posisi kursor di semua editor, login situs, isi formulir, proses terminal, posisi video, pemulihan layout identik lintas monitor, sinkronisasi cloud, dan penutupan paksa. Stowy tidak mematikan Windows. Pengguna tetap memutuskan kapan melakukan shutdown.

## 5. Satu contoh dari awal hingga kembali bekerja

**Contoh uji bersama untuk ketiga dokumen: “Analisis Sistem”.** Sebuah laptop memiliki sepuluh tab Chrome, dua dokumen Word, satu proyek Visual Paradigm, dan sebuah folder proyek yang dibuka di VS Code.

| Sumber | Pilihan | Di luar ruang kerja |
|---|---|---|
| Chrome | Lima tab referensi dalam satu profil biasa | Lima tab pribadi |
| Word | `Laporan.docx` | `CV.docx` |
| Visual Paradigm Desktop | `Diagram.vpp`, ditambahkan manual bila perlu | — |
| VS Code | Folder `SistemInformasi` sebagai proyek | Sesi terminal dan perubahan yang belum disimpan |

Jumlah yang disimpan **8 item**. Catatan “Lanjutkan diagram aktivitas dari alur persetujuan” dan tata letak tidak menambah hitungan. Pengelompokan aplikasi hanya membantu navigasi.

### 5.1 Hari pertama

1. Pengguna menginstal Stowy, menguji shortcut dan memilih apakah akan menghubungkan Chrome. Pengaturan berjalan saat masuk Windows bersifat pilihan.
2. Ia membuka **Panel cepat** melalui ikon tray atau `Ctrl+Alt+Space`, memilih **Simpan sesi**, lalu menamai ruang kerja.
3. Ia menandai delapan item tersebut. Daftar menampilkan jumlah terpilih untuk setiap aplikasi. Ia bisa menambahkan file yang gagal dikenali.
4. Setelah menulis catatan, ia menekan **Simpan saja**. Stowy menyimpan referensi secara lokal dan menyatakan semua jendela tetap terbuka.
5. Alternatifnya, ia memilih **Simpan & tutup**. Stowy mencatat ruang kerja dulu, lalu menampilkan daftar yang bisa ditutup. Jika status diagram belum bisa diperiksa, pengguna menyimpan proyek di Visual Paradigm. Saat ia kembali ke tinjauan, Stowy memeriksa ulang status tanpa menutup apa pun. Stowy membiarkannya terbuka bila integrasi tetap tidak dapat memastikan status.
6. Lima tab yang dipilih hanya boleh ditutup setelah persetujuan khusus tab. Tab lain dan CV tidak disentuh. Ringkasan membedakan item tersimpan dari item yang masih terbuka.

### 5.2 Keesokan hari

1. Pengguna menyalakan laptop, mencari “Analisis” di panel, lalu memilih **Lanjutkan**.
2. Stowy menggunakan kembali item yang identitasnya pasti, membuka yang belum tersedia, dan mencoba menempatkan jendela yang dikelolanya. Catatan langsung terlihat.
3. Jika diagram pindah, item lain tetap diproses. Pengguna memilih **Cari file**, mengonfirmasi lokasi pengganti, lalu mencoba lagi hanya untuk diagram.
4. Pengguna menemukan dua referensi baru. Melalui **Perbarui**, ia menambahkan keduanya. Tab yang sedang ditutup tetap terdaftar kecuali ia menghapusnya secara eksplisit. Versi terkini sekarang berisi sepuluh item.

## 6. Cakupan rilis dan prioritas

**P0** wajib untuk rilis 1.0. **P1** masuk setelah jalur aman teruji. **P2** memerlukan validasi kebutuhan tersendiri. Jika kebutuhan P0 tidak lolos uji, turunkan klaim integrasi atau tunda rilis, jangan menyembunyikan kegagalan.

| ID | Prioritas | Kemampuan | Batas selesai |
|---|---|---|---|
| P01 | P0 | Instalasi, tray, satu instans, shortcut | Bisa digunakan tanpa akun dan tanpa Chrome. Konflik shortcut memiliki jalan keluar. Shortcut awal tidak mengambil alih perintah bawaan aplikasi target yang diuji. |
| P02 | P0 | Panel cepat dan pencarian | Pengguna dapat mencari, menyimpan, atau melanjutkan dengan keyboard. |
| P03 | P0 | Pemilihan aplikasi dan item | Semua aplikasi yang jendelanya terbuka dapat dipilih. Yang isinya dikenali tersimpan bersama dokumen, folder, atau proyeknya. Sisanya tersimpan sebagai **Hanya aplikasinya** dan keterangan itu selalu terlihat. Pilihan individual, hitungan parsial, file manual dan folder proyek. |
| P04 | P0 | Chrome terhubung | Tab per jendela, satu profil biasa, urutan dan tab aktif yang dipilih. Alamat sensitif ditinjau sebelum disimpan. |
| P05 | P0 | Simpan dan perbarui | Transaksi lokal, catatan, tambah atau hapus anggota secara eksplisit. |
| P06 | P0 | Simpan & tutup dengan tinjauan | Hanya menutup target yang identitas dan kondisinya memenuhi syarat. |
| P07 | P0 | Lanjutkan dan perbaiki | Pemulihan bertahap, deteksi item terbuka, pilihan saat beberapa tab cocok, tata letak, coba lagi. |
| P08 | P0 | Koleksi pribadi | Detail, ubah nama, ikon dan banner, favorit, arsip, pulihkan, hapus referensi. |
| P09 | P0 | Pengaturan dan aksesibilitas | Bahasa Inggris (awal) dan Indonesia, sistem/terang/gelap, kaca adaptif, gerak minimal, izin, hapus data lokal. |
| P10 | P0 | Interupsi dan akuntabilitas | Ringkasan per item, batal aman, pemulihan setelah aplikasi berhenti mendadak. |
| P14 | P0 | Kirim masukan | Menu Laporkan bug dan Beri saran membuka formulir GitHub Issues di browser. Hanya versi Stowy dan Windows yang terisi. Pengguna meninjau dan mengirim sendiri. |
| P11 | P1 | Simpan dokumen melalui integrasi | Izin eksplisit per aplikasi, pemeriksaan hasil, Save As melalui aplikasi asli. |
| P12 | P1 | Riwayat dan opsi lanjutan | Checkpoint terbatas, grup tab bernama, mode perkecil, ganti ruang kerja. |
| P13 | P2 | Eksplorasi | Asal unduhan, tema tas komunitas, browser lain, dukungan platform baru. |

### Apa yang terjadi pada file asli?

- **Simpan saja** mencatat referensi. Ia tidak menulis, memindahkan atau menutup file.
- **Simpan & tutup** menambahkan tahap pemeriksaan. Rilis awal meminta pengguna menyimpan perubahan melalui aplikasi asal. File baru harus diberi nama dan lokasi sebelum bisa masuk sebagai dokumen.
- **Simpan dokumen otomatis** adalah integrasi lanjutan yang dapat diaktifkan pengguna setelah lulus uji per aplikasi. Tidak ada simulasi shortcut simpan ke semua jendela.
- **Hapus ruang kerja** menghapus referensi Stowy. File asli, tab yang sedang terbuka, dan proyek di disk tetap ada.

### Tingkat dukungan yang harus dipublikasikan

| Sumber | Minimum rilis 1.0 | Batas paling penting |
|---|---|---|
| Word dan Excel desktop | Pilih file tersimpan. Kenali dokumen aktif dan status jika adaptor tervalidasi. | Jika dokumen tidak dapat diisolasi, minta pengguna menutupnya sendiri. |
| Visual Paradigm Desktop | Pilih dan buka proyek `.vpp` melalui asosiasi yang sesuai. | Berkas pemulihan otomatis tidak menjamin perubahan tersimpan pada proyek utama. |
| VS Code | Pilih folder lokal dan buka sebagai proyek dengan instalasi yang dikenali. | Terminal dan tab editor yang belum disimpan tidak dipulihkan Stowy. |
| PDF dan folder | Referensi lokal, buka dengan pembaca atau Explorer. | Tidak menjamin halaman, posisi scroll, atau seluruh tab Explorer. |
| Google Chrome | Pemilihan tab HTTP(S) lewat ekstensi opsional, satu profil yang dihubungkan. | Isi halaman bisa berubah. Login, draf, unduhan aktif dan Incognito tidak dicadangkan. |
| Aplikasi lain | Peluncuran ulang aplikasi yang dikenali jika pengguna memilihnya secara eksplisit. | Diberi label “Hanya aplikasi”. Tidak dianggap menyimpan dokumen aktif. |

## 7. Sasaran terukur dan validasi

Angka berikut merupakan kriteria keputusan yang diusulkan. Tim perlu merekam baseline sebelum mengklaim penghematan apa pun. Pengukuran dilakukan pada sesi uji yang disetujui, tanpa telemetri penggunaan rutin.

| Ukuran | Definisi dan metode | Target awal |
|---|---|---|
| Ketepatan seleksi | Bandingkan daftar pilihan, rekaman tersimpan, dan target tindakan pada rangkaian regresi | 100% sesuai. Satu tindakan ke item di luar pilihan memblokir rilis. |
| Keselamatan | Hitung perubahan hilang yang disebabkan Stowy, penutupan paksa, dan klaim tersimpan yang salah | 0 peristiwa pada seluruh uji pengiriman |
| Keberhasilan melanjutkan | Item yang diverifikasi terbuka atau digunakan kembali dibagi semua item dalam skenario sehat dengan adaptor yang bisa diverifikasi | ≥95% pada minimal 30 sesi uji. Hasil tak terverifikasi dilaporkan terpisah. |
| Waktu kembali bekerja | Dari niat membuka ulang sampai delapan bahan siap dan peserta dapat menyebut langkah berikutnya | Median setidaknya 30% lebih cepat dari cara biasa dalam studi berpasangan |
| Kemudahan penggunaan | Peserta menyimpan pilihan yang benar, lalu melanjutkannya tanpa bantuan | Minimal 8 dari 10 peserta. Semua harus memahami peringatan perubahan belum tersimpan. |
| Respons dan sumber daya | Ukur seluruh proses milik Stowy, termasuk proses WebView terkait, pada skenario di FRD | Panel hangat p95 ≤300 ms. Saat diam, target rata-rata CPU <0,5% dan private working set ≤80 MiB. |

### Rencana studi kegunaan

Rekrut sepuluh peserta lintas aktivitas studi, administrasi, dan pengembangan. Gunakan file sintetis dan dua set tugas dengan kesulitan setara. Separuh peserta memulai dengan cara biasa, separuh dengan Stowy. Hitung juga waktu menyimpan agar penghematan saat membuka tidak menutupi beban saat menyimpan.

1. Minta mereka beralih tugas tanpa memasukkan CV atau tab pribadi. Amati apakah hitungan pilihan dipahami.
2. Sisipkan satu diagram yang belum disimpan. Tanyakan “Apa yang terjadi kalau laptop dimatikan sekarang?” sebelum pengguna menutup apa pun.
3. Setelah restart, pindahkan satu file contoh dan lepas monitor eksternal. Catat apakah peserta dapat menyelesaikan pemulihan tanpa membuka semua item dua kali.
4. Minta mereka memperbarui isi ruang kerja serta menghapusnya. Periksa apakah mereka tahu file asli masih ada.

Catat waktu, kesalahan, tindakan yang dibatalkan, dan alasan keraguan. Jangan merekam layar atau nama file pribadi tanpa persetujuan khusus.

## 8. Kendala operasional

- **Privasi.** Simpan hanya item terpilih. Judul, alamat web, catatan, dan lokasi file sensitif dilindungi secara lokal. Jangan mengambil screenshot desktop, cookie, isi clipboard atau isi dokumen. Pengguna dapat memutus Chrome dan menghapus catatan ruang kerjanya.
- **Performa.** Pemindaian saat diminta. Riwayat otomatis mati dan belum masuk P0. Jika kelak diaktifkan, hanya perubahan metadata yang disimpan. Hindari panel tersembunyi yang terus menggambar efek kaca.
- **Aksesibilitas.** Seluruh tugas inti dapat dioperasikan melalui keyboard. Bedakan pilihan parsial, status peringatan, dan kegagalan dengan bentuk serta teks. Dukung pengaturan kontras dan gerak Windows.
- **Ketersediaan.** Fitur lokal tidak memerlukan internet. Situs atau dokumen tersinkron yang memerlukan akses jaringan tetap mengikuti layanan asal.
- **Distribusi.** Sediakan panduan instalasi, penghapusan data, daftar versi yang diuji, informasi penandatanganan installer, serta petunjuk membangun dari kode sumber. Kode dan aset Stowy berlisensi MIT. Setiap installer menyertakan `LICENSE.txt` dan `THIRD-PARTY-LICENSES.txt`, yang disusun ulang dengan `node uji/lisensi.mjs` setiap kali dependensi berubah.
  - **Nomor versi.** Aplikasi memakai SemVer. Alpha memakai 0.1.0-alpha.N sampai tahap itu selesai. Mulai beta, akhiran seperti `-beta.1` tidak dipakai lagi. Nomor versi dokumen ini terpisah dari versi aplikasi.

    | Keadaan | Nama yang dibaca pengguna | Tag GitHub |
    |---|---|---|
    | Beta pertama | Stowy 0.2 Beta | `v0.2.0` |
    | Perbaikan bug | Stowy 0.2.1 Beta | `v0.2.1` |
    | Fitur baru | Stowy 0.3 Beta | `v0.3.0` |
    | Rilis stabil | Stowy 1.0 | `v1.0.0` |

    Semua versi sebelum 1.0 ditandai *pre-release* di GitHub. Sebelum beta pertama terbit, uji **Perbarui sekarang** dari alpha terakhir ke 0.2.0.
  - **Unduhan.** GitHub Releases pada repo proyek menjadi satu-satunya sumber resmi installer `.exe`. Setiap rilis memuat nomor versi, catatan perubahan, batas yang diketahui, dan checksum SHA-256. File hasil build tidak disimpan di dalam repo.
  - **Landing page.** Satu halaman statis di GitHub Pages memperkenalkan Stowy: masalah yang diselesaikan, cara kerja, tangkapan layar asli, syarat sistem, ringkasan privasi, dan tautan ke repo. Tombol unduh mengarah ke GitHub Releases. Sumbernya ada di folder `situs`. Halaman tidak memakai pelacak dan tidak menjanjikan fitur yang belum lulus uji.
  - **Urutan.** Repo boleh dibuka setelah lisensi ditetapkan. Landing page dibuat setelah alpha memiliki tampilan nyata, dan diterbitkan bersama alpha publik. Tombol unduh memakai label tahap yang berlaku, yaitu alpha atau beta, sampai rilis 1.0.
  - **Peringatan Windows.** Installer tanpa tanda tangan digital dapat memicu SmartScreen. Jika rilis beta belum ditandatangani, jelaskan hal itu di dekat tombol unduh beserta cara mencocokkan checksum.
- **Penerbitan ekstensi.** Mulai rilis 1.0, pengguna umum memasang ekstensi melalui Chrome Web Store. Selama alpha dan beta, ekstensi dipasang manual dengan panduan di aplikasi dan README. Siapkan akun penerbit, kebijakan privasi, alasan izin `tabs` dan `nativeMessaging`, serta materi listing. Waktu tinjauan berada di luar kendali tim. Stowy tetap dapat dipakai tanpa ekstensi, dengan status itu dinyatakan jelas. Rilis 1.0 menunggu persetujuan karena P04 termasuk P0, kecuali cakupannya diubah di dokumen ini.

## 9. Risiko, keputusan, dan rencana rilis

| Risiko | Tanggapan | Pemilik |
|---|---|---|
| Pengguna mengira sesi adalah cadangan | Jelaskan di dekat tombol simpan, tampilkan status per item, uji pemahaman | Produk dan desain |
| Adaptor salah mengenali dokumen atau tab | Gunakan identitas yang stabil, periksa ulang, batalkan tindakan jika berubah | Desktop dan browser |
| Profil salah atau tautan sensitif tersimpan | Satu profil terhubung, pratinjau domain, tinjau tautan berparameter, lindungi penyimpanan | Browser dan privasi |
| Panel terasa berat atau teks menghilang pada wallpaper | Efek tunggal adaptif, permukaan solid, uji perangkat dengan GPU terintegrasi | Desain dan QA |
| Pemulihan membuka puluhan aplikasi sekaligus | Batasi pembukaan paralel dan izinkan pembatalan | Desktop |
| Aplikasi pihak ketiga berubah | Matriks versi dan jalur manual, turunkan dukungan yang gagal saat diuji | Pemelihara integrasi |
| Ekstensi ditolak, tertunda, atau diperbarui lebih dulu daripada aplikasi | Minta izin minimum, ajukan selama beta dan jauh sebelum 1.0, periksa versi protokol, pertahankan jalur tanpa Chrome | Browser dan rilis |
| Shortcut global mengambil alih perintah aplikasi lain | Uji pada aplikasi target, mudah diubah atau dikosongkan, tray selalu tersedia | Desktop dan QA |

### Tahapan berdasarkan bukti

1. **Pembuktian teknis.** Uji sambungan Chrome, pemulihan satu folder dan satu dokumen, kondisi jendela campuran, konsumsi panel kaca, dan shortcut awal pada aplikasi target. Pastikan batas adaptor diketahui.
2. **Alpha lokal.** Selesaikan alur Simpan saja → restart → Lanjutkan → Perbarui. Lulus uji referensi lokal, pemilihan tab dan penyimpanan gagal.
3. **Beta publik.** Mulai dengan 0.2.0 setelah semua syarat ini terpenuhi:
   - 5 sampai 10 orang sudah mencoba alpha, dengan aplikasi yang berbeda-beda.
   - Satu minggu berlalu tanpa bug besar baru, dan tidak ada bug besar yang tersisa. Bug besar berarti sesi hilang, item yang salah terbuka, atau Stowy tidak bisa dibuka.
   - **Perbarui sekarang** berhasil lewat GitHub di laptop pengelola dan minimal satu penguji lain.
   - Dokumen Excel dan pembaca PDF sudah diuji, dan batasannya ditulis di catatan rilis.

   Selama beta, kerjakan pengembalian posisi jendela serta Simpan & tutup. Aktifkan Simpan & tutup hanya untuk target yang telah lolos, dan nonaktifkan jalur tutup yang belum aman. Lakukan studi pengguna dan uji aksesibilitas. Ajukan ekstensi ke Chrome Web Store begitu biaya pendaftaran tersedia. Bagikan installer melalui GitHub Releases sebagai prarilis dan perbarui landing page.
4. **Rilis 1.0.** Semua P0 di [matriks FRD](FRD.md) lulus, ekstensi disetujui dan tersedia di Chrome Web Store, serta tidak ada cacat kehilangan data, kebocoran, atau tindakan salah sasaran. Terbitkan installer 1.0 di GitHub Releases dan perbarui landing page. Publikasikan keterbatasan dan cara pemulihan yang teruji.
5. **Setelah 1.0.** Prioritaskan P11 bila pengguna paling sering tertahan di tinjauan simpan. Pilih P12 jika masalah terbesarnya adalah mengulang pilihan sesi.

### Keputusan yang masih terbuka

| Keputusan | Usulan awal | Bukti untuk menetapkan |
|---|---|---|
| Versi Office dan edisi Visual Paradigm yang didukung penuh | Publikasikan dukungan per fitur, bukan per merek | Uji aplikasi terpasang dengan dokumen tunggal, multi-jendela, simpan gagal |
| Kelayakan efek kaca pada perangkat kelas bawah | Mode adaptif dengan alternatif solid | [Perangkat pertama](prototipe/HASIL.md) memenuhi target dengan kaca maupun solid. Ukur perbandingan respons, memori dan keterbacaan pada perangkat target |
| Perlukah checkpoint otomatis? | Tetap manual di 1.0 | Temuan kehilangan konteks pada beta dan persetujuan penyimpanan riwayat |
| Shortcut awal | `Ctrl+Alt+Space`. Pengguna selalu dapat menggantinya. | Sudah terpakai aplikasi lain pada [perangkat uji pertama](prototipe/HASIL.md). Uji pada Word, Excel, VS Code, Chrome, Visual Paradigm, tata letak keyboard dengan AltGr, dan utilitas peluncur yang umum |
| Penandatanganan installer | Coba program sertifikat untuk proyek open source sebelum membeli | Syarat dan biaya program, serta perilaku SmartScreen pada installer beta |
| Alamat landing page | `https://reyhanarmada.github.io/Stowy/` | Pemeriksaan nama dan merek "Stowy" sebelum membeli domain |
| Pemilik akun penerbit ekstensi | Akun khusus proyek dengan pemilik cadangan | Keputusan pengelola sebelum pengajuan pertama |

## 10. Paket serah terima

- **Produk:** dokumen ini menentukan prioritas dan arti keberhasilan.
- **Engineering dan QA:** [FRD.md](FRD.md) menetapkan kondisi operasi, hasil, alur gagal, dan pengujian.
- **Desain:** [design.md](design.md) mendefinisikan bahasa visual, komponen, interaksi, dan uji keterbacaan.

Jika ada konflik, keselamatan data dan batas izin pada FRD mengalahkan contoh visual. Perubahan cakupan ditulis dahulu di PRD, kemudian diperbarui pada ID kebutuhan, kasus uji, dan layar terkait.

### Riwayat revisi

| Versi | Perubahan | Alasan |
|---|---|---|
| 1.19 | Syarat masuk beta yang bisa diperiksa, format versi tanpa akhiran mulai 0.2.0, dan syarat Chrome Web Store pindah dari beta ke 1.0. FRD 1.15 mengikuti | Nomor versi alpha sulit dibaca, dan biaya pendaftaran Chrome Web Store belum tersedia |
| 1.18 | Semua layar selain panel cepat menjadi satu jendela dengan navbar. Ikon aplikasi asli dari Windows, logo situs dari browser, gambar sesi pilihan pengguna, dan 10 banner rubah. Istilah "ruang kerja" di antarmuka menjadi "sesi". FRD 1.14 dan desain 1.3 mengikuti | Pengguna merasa terlalu banyak jendela dan tombol pindah, dan maskotnya monoton |
| 1.17 | Bahan pengajuan Chrome Web Store dan halaman kebijakan privasi. Stowy harus mengenali ID dari toko sebelum ekstensi diajukan | Memasang ekstensi secara manual paling menyulitkan pengguna baru |
| 1.16 | Periksa pembaruan dan Perbarui sekarang, hanya menghubungi GitHub saat diklik. Kunci penanda tangan disimpan pemilik proyek di luar repo. FRD 1.13 mengikuti | Penguji publik perlu tahu ada versi yang sudah diperbaiki |
| 1.15 | Sesi lama tetap bisa membuka tab setelah ekstensi dipasang ulang. FRD 1.12 mengikuti | Pengguna memasang ulang ekstensi, lalu semua tab lama gagal |
| 1.14 | Ekstensi memuat ulang dirinya setelah Stowy diperbarui. FRD 1.11 mengikuti | Browser pengguna masih menjalankan ekstensi lama setelah memasang alpha.9 |
| 1.13 | Tab satu sesi berkumpul di satu jendela walau dibuka satu per satu, dan Stowy menunggu browser sampai 45 detik. FRD 1.10 mengikuti | Ditemukan pengguna setelah menyalakan ulang Windows |
| 1.12 | Bahasa awal aplikasi menjadi Inggris, dengan Indonesia sebagai pilihan di Pengaturan. Landing page, README, formulir GitHub, dan catatan rilis berbahasa Inggris. FRD 1.9 dan desain 1.2.9 mengikuti | Stowy ditujukan juga untuk pengguna di luar Indonesia |
| 1.11 | Landing page dan tombol unduh diterbitkan mulai alpha publik, bukan beta | Masukan pengguna lebih cepat terkumpul, dengan status alpha dan batasannya dinyatakan di halaman |
| 1.10 | Perekam shortcut menolak kombinasi umum seperti `Ctrl+C`. FRD 1.8 mengikuti | Dibereskan sebelum repo dibuka untuk umum |
| 1.9 | Lisensi ditetapkan MIT. README, daftar lisensi pihak ketiga, dan catatan rilis pertama tersedia. Formulir masukan mengarah ke repo proyek. FRD 1.7 mengikuti | Persiapan membuka repo untuk umum |
| 1.8 | Setiap jendela punya tombol **Kembali** ke layar asalnya. design.md 1.2.7 mengikuti | Percobaan 0.1.0-alpha.4: pengguna harus menutup jendela untuk kembali |
| 1.7 | Tab browser dapat dipilih dan dibuka lagi lewat ekstensi yang dipasang manual, termasuk di browser lain berbasis Chromium. Tautan resmi Chrome Web Store tetap menjadi syarat beta. FRD 1.6 dan design.md 1.2.6 mengikuti | Percobaan alpha: pengguna mencari pilihan tab, dan browser hariannya bukan Google Chrome |
| 1.6 | Item dapat dibuka atau dihapus satu per satu, tema dapat dipilih, dan tombol jendela berbentuk bulat di kiri. FRD 1.5 dan design.md 1.2.5 mengikuti | Percobaan 0.1.0-alpha.2: Notepad sempat ditolak Windows, dan pengguna ingin mengatur isi sesi tanpa membuka layar Perbarui |
| 1.5 | Semua aplikasi terbuka dapat dipilih, bukan hanya yang dokumennya dikenali. Deteksi dikerjakan sebelum Chrome. FRD 1.4 dan design.md 1.2.4 mengikuti | Percobaan alpha pertama: tiap orang memakai aplikasi berbeda, dan memilih file satu per satu terasa seperti pekerjaan tambahan |
| 1.4 | FRD 1.3 dan design.md 1.2.3: WebView ditidurkan saat panel tertutup, shortcut lain diminta saat bentrok, dan sudut panel kaca mengikuti Windows | Terbukti pada prototipe dan aplikasi alpha |
| 1.4 | P14 Kirim masukan dan aturan nomor versi aplikasi | Pengguna awal perlu jalur mudah untuk melaporkan bug dan memberi saran |
| 1.3 | design.md 1.2.2: enam pose rubah, satu untuk tiap keadaan | Satu pose yang sama di semua layar terasa membosankan |
| 1.3 | design.md 1.2.1: rubah mengintip di S03, tidak lagi berdiri seluruh badan | Badan penuh terlalu kecil dan terasa menempel di kepala layar |
| 1.3 | Hasil prototipe panel dicatat pada keputusan terbuka | Pengukuran pertama tersedia untuk waktu muncul, memori, dan bentrokan shortcut |
| 1.3 | Installer didistribusikan melalui GitHub Releases, dengan landing page di GitHub Pages | Pengguna umum memerlukan tempat unduh resmi dan penjelasan singkat tanpa harus membaca repo |
| 1.2 | Arah visual baru di design.md: maskot dan logo rubah bersaku, gradasi coral, dan huruf Schibsted Grotesk. FRD tidak berubah. | Pengelola menginginkan tampilan yang lebih hangat dan berkarakter |
| 1.1 | Shortcut awal menjadi `Ctrl+Alt+Space` | Kombinasi lama dipakai sebagai perintah di Word, Excel, dan VS Code |
| 1.1 | Tinjauan tutup berlaku 10 menit dan diperiksa ulang saat pengguna kembali | Batas 60 detik terlalu singkat untuk menyimpan dokumen di aplikasi asal |
| 1.1 | Layar S03a untuk alamat sensitif dan S06a untuk beberapa tab yang cocok | Perilaku ada di FRD tetapi belum memiliki desain |
| 1.1 | Penerbitan melalui Chrome Web Store dan pemeriksaan versi ekstensi | Ekstensi memiliki jalur tinjauan dan pembaruan yang terpisah dari installer |
| 1.0 | Usulan awal | — |
