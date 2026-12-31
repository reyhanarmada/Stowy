# Bahan Chrome Web Store

Bahan ini belum dikirim ke Google. Teks di dalam kotak ditempel apa adanya ke dasbor.

Paketnya dibuat dengan `node uji/toko.mjs` dari folder `app`, dan hasilnya ada di `target/toko`.

## Store listing

Nama dan ringkasan diambil dari `extension/manifest.json`.

**Description**

```text
Stowy saves the browser tabs you choose together with the apps, documents, and folders you're working on, then opens them again later.

This extension needs the free Stowy app for Windows 11. It doesn't do anything on its own. Get the app at https://reyhanarmada.github.io/Stowy/

How it works
1. Open Stowy and choose "Save session".
2. Select the tabs you want to keep. Leave out the rest.
3. When you're ready to continue, click "Resume". Tabs that are still open aren't opened twice.

What it reads
The extension reads the titles, addresses, and site icons of your open tabs, which is web browsing activity, only when you save, update, or resume a session in Stowy. It passes them to the Stowy app on the same computer. It doesn't send them over the internet, and it doesn't read page contents, passwords, cookies, history, or incognito windows.

Good to know
- Stowy is an early version, so don't make it your only record of important work.
- Form entries, scroll positions, and tab groups don't come back.
- Stowy is open source: https://github.com/reyhanarmada/stowy
```

| Kolom | Isi |
|---|---|
| Category | Workflow & Planning |
| Language | English |
| Store icon | `extension/icons/icon-128.png` |
| Screenshots | `gambar-1.png`, `gambar-2.png`, `gambar-3.png` |
| Small promo tile | `promo-kecil.png` |
| Homepage URL | `https://reyhanarmada.github.io/Stowy/` |
| Support URL | `https://github.com/reyhanarmada/stowy/issues` |

## Privacy

**Single purpose**

```text
Lets the Stowy app on the same computer list the user's open tabs, so the user can save selected tabs and reopen them later.
```

**tabs**

```text
Stowy shows the titles and addresses of open tabs so the user can choose which ones to save. When the user resumes a session, the extension checks which saved tabs are already open, so it doesn't open them twice, and opens the others in the right window.
```

**favicon**

```text
Shows each tab's site icon next to its title, so the user can recognize tabs in the list. Icons come from the browser's own storage. The extension makes no request to the websites.
```

**nativeMessaging**

```text
The extension works only with the Stowy app for Windows. Native messaging is how it receives requests from the app and returns the list of open tabs. Tab data goes only to the app on the same computer.
```

**storage**

```text
Stores a random ID that tells browser profiles apart, and the last Stowy version the extension reloaded for. Tab data isn't stored in the extension.
```

| Kolom | Isi |
|---|---|
| Remote code | No, I am not using remote code |
| Data usage | Centang **Web history** saja |
| Certifications | Centang ketiganya, setelah Anda membacanya dan setuju |
| Privacy policy URL | `https://reyhanarmada.github.io/Stowy/privacy.html` |

## Test instructions

```text
The extension needs the free Stowy app for Windows 11 x64. No account is needed.

1. Download and run the installer from https://github.com/reyhanarmada/stowy/releases. It isn't code signed yet, so Windows may show a SmartScreen warning.
2. In Stowy, open Browser tabs and click "Connect browser".
3. Click the Stowy extension icon in the browser. The page then shows "Connected".
4. Open a few web pages, then choose "Save session" in Stowy and select some tabs.
5. Close those tabs and click "Resume" in Stowy. They open again.
```

## Urutan

1. Terbitkan halaman kebijakan privasi, lalu unggah paketnya sebagai draf. **Jangan kirim untuk ditinjau.**
2. Salin **Item ID** dan public key dari tab Package.
3. Stowy versi berikutnya mengenali ID itu. Stowy sampai alpha.12 menolak ekstensi dari toko karena ID-nya berbeda.
4. Setelah versi itu terbit di GitHub, kirim untuk ditinjau. Kalau urutannya dibalik, peninjau mendapati ekstensi yang tidak bisa tersambung.
