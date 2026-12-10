<div align="center">
  <h1>Messaging v0.3.1</h1>
  <p>Eight messaging, mail, and classroom services in one Windows desktop app.</p>
  <p><a href="#whats-new-in-v031">What's new</a> · <a href="#using-messaging">Using Messaging</a> · <a href="#build-on-windows">Build on Windows</a> · <a href="#release-history">Release history</a> · <a href="CHANGELOG.md">Changelog</a></p>
  <img src="docs/screenshots/messaging-v0.2.jpg" alt="Messaging v0.2 on Windows with eight service icons, Slack selected, and Slack's official workspace sign-in page" width="880">
</div>

## What's new in v0.3.1

v0.3.1 brings two things: attachments that download when you click them, and a redesigned shell with five themes.

### 📎 Attachments download when you click them

In v0.3.0, clicking a PDF or any other attachment in Discord did nothing. No window opened, no file was saved, and nothing appeared in the Downloads pane. Now the file saves to your Windows Downloads folder and shows up in the pane, with no stray window left behind. A file the site shows instead of downloading, such as an image, opens in a Messaging window.

**What was wrong.** Two separate faults stacked on top of each other:

1. **The click never reached WebView2.** `tauri-plugin-opener` adds a click script to every webview by default, the service views included. It cancelled every `target="_blank"` link and tried to pass it to the app over IPC, which service views are not allowed to use. Discord attachment links are `target="_blank"` links, so each click was silently dropped.
2. **The attachment's window was refused.** Discord opens an attachment in a new window on its file host, `cdn.discordapp.com`. Messaging's popup rules refused windows to file hosts for Discord, WhatsApp and Telegram. So even once the click got through, nothing opened and no download started.

Fixing those two exposed two more:

3. **Downloads stuck on Saving.** When a window opens only to fetch a file, Chromium closes it and hands the download to the page that opened it. WebView2 then never reports that the download finished.
4. **A second Downloads panel.** WebView2's own Downloads panel opened over the service whenever a download was handed back.

**How we found it.** v0.3.1 adds a trace of every popup, navigation and download decision. Debug builds always print it, and release builds print it when `MESSAGING_DEBUG_LINKS=1` is set. With the trace on, real mouse clicks on attachments in a signed-in Discord showed each fault in turn, starting with a click that produced no event at all.

**How each fault was fixed.**

| Fault | Fix |
| --- | --- |
| Opener click script | Turned off with `open_js_links_on_click(false)`. The shell never used it, and Messaging routes links with its own rules in `links.rs`. |
| Refused file windows | Each service has a named list of attachment hosts. A deliberate click to one of them, or to a `blob:` file created by the service's own page, opens a hidden service window. The window is shown only if it displays a document. Scripted popups stay blocked, and external links still open in your browser. |
| Lost completion | The hidden window is kept until the file arrives at the path Messaging chose. WebView2 writes to a temporary file and renames it when the download completes, so the file's arrival marks the download done. The window then closes. |
| Second Downloads panel | Closed as soon as it opens. Messaging has its own Downloads pane. |

Checked in signed-in Discord: clicking a file name, clicking its Download icon, saving the same file twice, and saving an archive after Discord's own warning. A Gmail attachment and a WhatsApp document saved from the chat still work. WhatsApp documents that open a window first use the same new path, which has not yet been checked on its own.

### 🖌️ A new look

Everything Messaging draws itself has been redesigned: the rail, the notice strip, the empty and loading states, Settings and Downloads. Service pages are untouched and keep their own appearance.

### 🎨 Five ways to look

| Theme | Feel |
| --- | --- |
| **Match Windows** | Follows your Windows light or dark mode, switching live when Windows does |
| **Graphite** | Charcoal and mint, the original look |
| **Lamplight** | Warm graphite, amber controls, soft ivory text |
| **Midnight** | Deep navy, sky accent |
| **Paper** | Warm ivory, terracotta accent |

Pick one under **Settings → Appearance**. Each option shows a live miniature of the shell in that theme. The choice applies instantly, recolours the native Windows title bar, is saved between launches, and loads before the window appears, so there is no flash of the wrong theme. Switching never reloads a service.

### ✨ A calmer, clearer shell

| Area | What changed |
| --- | --- |
| **Rail** | Clear hover, pressed, selected and focus states, a ring while a service opens, unread badges with a cut-out ring, and a progress ring on Downloads while files are saving. |
| **Notices** | Errors appear above the page with a **Retry** button that repeats the failed action. The download strip has **Open**, **Show in folder** or **Show downloads**, and pauses its 8 second countdown while you hover or focus it. |
| **Start screen** | With nothing selected, a grid of all eight services. Opening a service shows a spinner until its page appears. |
| **Settings** | Cards for Appearance, Windows startup and tray, Services and About. Switches respond instantly and roll back if saving fails. |
| **Downloads** | Grouped under Today, Yesterday and Earlier, with file-type icons, relative times, a menu for **Show in folder** and **Remove from list**, and a clear badge on programs, which only ever open in their folder. |

Every pane works from a 520 px window to a full-screen 1920 px one. Everything is reachable by keyboard with a visible focus ring, and it respects Windows high contrast and reduced-motion settings.

<details>
<summary><strong>Under the hood</strong></summary>

- Built with [shadcn-svelte](https://www.shadcn-svelte.com/) components on Tailwind CSS v4, with [Lucide](https://lucide.dev/) icons. Fonts and icons are bundled, with nothing loaded from the web.
- Themes are token sets on `<html data-theme>`, defined once in `src/app.css`. Components never use raw colours.
- Rust stores the choice in `appearance.json`. A missing or unknown value falls back to Graphite without touching other settings.
- `pnpm test` runs Vitest. It checks every theme's text, control and focus contrast and confirms that the native title bar colours match the CSS.

</details>

## What's new in v0.3.0

### 📥 Downloads, inside Messaging

Before v0.3, clicking a PDF, an attachment or any other download link inside a service did nothing. Now the file saves straight to your Windows **Downloads** folder, and Messaging keeps track of it. You no longer need to open the service in a browser to get a file.

| | What you get |
| --- | --- |
| **Rail button** | A download arrow above the Settings gear, with a mint badge counting downloads in progress. |
| **Downloads pane** | Opens like Settings, newest first. Each row shows the file name, the service it came from, and its state: a spinner while saving, a check when done, a mark when it failed. |
| **Actions** | **Open**, **Show in folder** and **Remove** on every row, plus **Clear finished** for the whole list. Remove only takes the row off the list. The file stays on disk. |
| **Finish toast** | A short banner above the service when a file finishes. Click it to open the file. A failed download takes you to the pane instead. |
| **History** | The list is saved between launches. A download interrupted by closing the app is marked done if its file arrived, otherwise failed. |

```mermaid
flowchart LR
    A["Click a download in<br/>Gmail, Slack, Discord,<br/>WhatsApp…"] --> B["Messaging picks a safe,<br/>unique file name"]
    B --> C["Saving…<br/>badge + spinner"]
    C -->|finished| D["✓ Done<br/>toast → Open"]
    C -->|interrupted| E["✕ Failed<br/>shown in the pane"]
```

### Works everywhere a file can come from

- **Every service and every popup.** Downloads in a service view or in a popup window it opens are saved the same way.
- **Attachments that open a window first.** Since v0.3.1, clicking a Discord attachment, or a file on another service's file host, opens a hidden Messaging window. A file that downloads saves with no window left behind. A file the site shows instead, such as an inline PDF or image, appears in that window. Before v0.3.1 these clicks did nothing in Discord.
- **blob: and data: links**, as used by WhatsApp Web and other in-page generated files, save like ordinary links when the page downloads them directly. Since v0.3.1 a window that WhatsApp Web opens for one of its own blob: files is allowed too. This has not yet been checked in a signed-in WhatsApp.
- **Same file twice?** The second copy becomes `report (1).pdf`, then `report (2).pdf`, and so on. Two downloads running at once never claim the same name.
- **No Downloads folder?** It is created.

### Safe by default

- **Programs are never launched.** `.exe`, `.msi`, `.bat`, `.cmd`, `.ps1`, `.vbs`, `.scr`, `.lnk` and similar files only open in their folder, never run.
- **Clean file names.** Characters Windows rejects, reserved device names such as `CON`, trailing dots, and hidden text-direction characters that can disguise an extension are all removed.
- **The interface never handles file paths.** Open and Show in folder name a download by its id, and the app looks up the path itself.

### Under the hood

| Layer | Change |
| --- | --- |
| Rust | New `downloads` module: one shared WebView2 download handler, a `Downloads` state, a `downloads-changed` event, and five commands for listing, opening, revealing, removing and clearing. Uses `tauri-plugin-opener`. |
| Shell | Settings and Downloads share one overlay model, so either pane hides the active service view and **Esc** closes whichever is open. |
| Svelte | New `Downloads.svelte` pane, a rail button with a badge, and a toast bar, all in the existing charcoal and mint styling. |
| Tests | Unit tests cover file-name cleaning, duplicate numbering, executable detection, data-URL storage, matching a finished download to its row, and the overlay model. |

## Using Messaging

**Services** · Telegram, Discord, WhatsApp, Google Classroom, Slack, Microsoft Teams, Messenger, and Gmail.

- **Sign in on the provider's page.** Messaging uses the official websites in WebView2 and requires no developer account, API key, or OAuth client file. Google may limit sign-in in embedded browsers. [Google Account Help](https://support.google.com/accounts/answer/7675428)
- **Switch freely.** Service pages stay loaded while you move between them or open Settings. A valid provider session can survive a full app restart.
- **Choose what runs in the background.** Use **Close to system tray** to keep Messaging running when the window closes. The tray menu offers **Show window** and **Quit**. **Start in the tray when I sign in to Windows** controls Windows startup, and **Load at sign-in** chooses the services preloaded during that quiet launch.
- **Make it yours.** Choose Match Windows, Graphite, Lamplight, Midnight or Paper in **Settings → Appearance**.
- **Download files in place.** Downloads save to your Windows Downloads folder. The rail's download button lists them, and you can open or show each one from there.
- **Opt in to alerts.** Eligible website notifications show a generic Windows banner. Selecting it restores Messaging and opens the originating service. Delivery depends on the service and Windows notification settings.

## Build on Windows

The app uses Tauri 2, Rust, Svelte 5, TypeScript, pnpm, and Microsoft Edge WebView2. Development requires Node.js, pnpm, the Rust MSVC toolchain, Visual Studio C++ Build Tools, and WebView2.

```powershell
pnpm install --frozen-lockfile
pnpm tauri dev
```

Run the checks and package the x64 Windows installer from the repository root.

```powershell
pnpm check
pnpm test
pnpm build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build
```

The installer is written to `src-tauri/target/release/bundle/nsis/Messaging_0.3.1_x64-setup.exe`. Install that build to use the Windows startup registration switch.

## Release history

Earlier release notes are kept here unchanged. The [changelog](CHANGELOG.md) has every release, including the original v0.1 development milestones.

<details>
<summary><strong>v0.2.1</strong> · External links open in the default browser</summary>

External web links from Discord and the other service views now open in your Windows default browser. If Discord asks you to confirm a destination, choose **Open Link** to continue. The browser receives the full URL, and Messaging keeps the current service page open with its draft and scroll position. Google Drive handles sign-in and file access in the browser. See the [changelog](CHANGELOG.md) for the full development history.

</details>

<details>
<summary><strong>v0.2.0</strong> · New shell, Settings pane, Messenger and Gmail</summary>

| Area | What changed |
| --- | --- |
| **Window and navigation** | A 64 px charcoal rail gives the provider page more room. The selected service has a mint marker, the native Windows title follows the selection, and full-name tooltips work with the mouse and keyboard. The service list scrolls in short windows while the Settings gear stays in place. |
| **Settings** | The gear opens a dedicated pane with Windows startup and tray controls plus separate **Load at sign-in** and **Desktop alerts** switches for each eligible service. Controls stack in narrow windows. Press **Esc** to return to the loaded service. |
| **Messenger** | Opens [Facebook Messages](https://www.facebook.com/messages/) in its own persistent profile. Meta handles sign-in and any verification steps. |
| **Gmail** | Opens [Gmail](https://mail.google.com/) using Google's account chooser. Gmail and Classroom use separate profiles, so you can sign in with a personal inbox and a school account independently. |

Messenger and Gmail start with preloading and desktop alerts off. Their unread badges depend on a recognizable title from the service itself. A number in a Gmail subject or a Messenger thread title does not create a badge.

</details>

<details>
<summary><strong>v0.1.0</strong> · The first eight-service build</summary>

See the [v0.1 milestones in the changelog](CHANGELOG.md#v010) and the [v0.1 README](https://github.com/rifatpriyo/clustered/blob/0197ffa/README.md).

</details>
