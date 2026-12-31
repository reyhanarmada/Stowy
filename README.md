<p align="center"><img src="assets/brand/logo.svg" width="96" alt=""></p>

# Stowy

Save part of the work you have open on Windows, then pick it up again later.

You choose which tabs, documents, folders, and apps to keep, add a note, and close the rest without worry. When you're ready to work again, one button opens them.

![Stowy with four sample sessions](docs/gambar/koleksi.png)

> **Status: alpha.** Stowy is at an early stage and has been tested on very few devices. Use it to try things out and give feedback, not as your only record of important work.

## What it does

- Lists the apps you have open so you can choose from them. Word documents, Explorer folders, and VS Code projects are saved with their locations. Excel is designed to work the same way but hasn't been tested.
- Lets you choose tabs one by one or all at once, window by window, in Chrome and other Chromium browsers.
- Lets you add files or folders by hand.
- Resumes a whole session, or opens a single item.
- Shows each app with its own icon and each tab with its site's icon. You can give a session your own picture and one of ten fox banners.
- Helps you find files that have moved, then updates their location.
- Opens a quick panel with a shortcut you can change.
- Speaks English by default. You can switch to Indonesian in **Settings**.

Stowy saves **locations**, not contents. Save your document changes in their own apps first.

## Install

You need Windows 11 x64.

1. Download `Stowy_…_x64-setup.exe` from the [Releases page](https://github.com/reyhanarmada/stowy/releases).
2. Compare its checksum with the release notes:

   ```powershell
   Get-FileHash .\Stowy_0.1.0-alpha.14_x64-setup.exe
   ```

3. Run the installer. It doesn't need administrator access.

The installer isn't digitally signed yet, so Windows may show "Windows protected your PC". If the checksum matches, choose **More info**, then **Run anyway**.

### Update

From 0.1.0-alpha.12, open **Settings > Updates**, click **Check for updates**, then **Update now**. Stowy checks the update's signature, installs it, and opens again. If you have an older version, run the new installer over it. Your sessions stay either way.

### Connect your browser

The extension isn't in the Chrome Web Store yet, so you install it by hand:

1. In Stowy, open **Browser tabs**, then click **Connect browser**.
2. In your browser, open `chrome://extensions` and turn on **Developer mode**. Keep it on, or the browser turns the extension off.
3. Click **Load unpacked**, then choose the folder that Stowy shows you.

It has been tested in Google Chrome and Helium.

## Privacy

- Stowy has no account, trackers, or server, and it doesn't send your data anywhere. It contacts GitHub only when you click **Check for updates** or **Update now**.
- Your data is stored in `%LOCALAPPDATA%\Stowy`. Session contents are encrypted with Windows data protection, so they can only be read through your Windows account.
- The extension reads tab titles, addresses, and site icons when you save or resume a session. It doesn't read page contents, history, cookies, or incognito windows.
- App and site icons are saved with your sessions, so they still show when an app is gone. Site icons come from your browser, not from the internet.
- Access codes that Stowy recognizes in tab addresses are removed before saving. This filter may not catch every secret, so check the tabs you choose.
- **Report a bug** and **Suggest an idea** open a GitHub form with only your Stowy and Windows versions filled in.

Uninstalling Stowy doesn't delete your sessions. To remove them too, delete the `%LOCALAPPDATA%\Stowy` folder after uninstalling.

## Current limits

- Form entries, scroll positions, and tab groups don't come back.
- If Stowy can't tell what an app has open, it only reopens the app.
- Window positions aren't restored yet.

The [test results](docs/alpha/hasil-uji.md) have the details, in Indonesian.

## Build from source

You need [Rust](https://rustup.rs), Node.js 24, and the Microsoft C++ Build Tools.

```powershell
cd app
npm ci
npm run tauri build
```

The installer appears in `target\release\bundle\nsis`. To run the tests:

```powershell
cargo test --workspace
```

```powershell
npm --prefix app test -- --run
```

| Folder | Contents |
|---|---|
| `core` | Storage, search, and item rules (Rust) |
| `app` | Desktop app (Tauri, React) |
| `extension` | Browser extension |
| `situs` | Landing page, no build step |
| `docs` | Test results, plans, and release notes |

The [product goals](PRD.md), [behavior](FRD.md), and [design guide](design.md) are written in Indonesian, as are the code comments.

Interface text lives in [`app/src/i18n.ts`](app/src/i18n.ts), with English as the source and Indonesian as its translation.

## Feedback

Open **Settings**, then **Report a bug** or **Suggest an idea**, or write directly in [Issues](https://github.com/reyhanarmada/stowy/issues). Anyone can read reports, so hide private file names and private details in screenshots.

## License

[MIT](LICENSE). Third-party libraries and assets are listed in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt). App names and logos shown on the landing page and in screenshots belong to their owners and aren't covered by the MIT license.
