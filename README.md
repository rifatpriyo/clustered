<div align="center">

<img src="docs/logo.png" width="64" height="64" alt="">

<h1>oriole</h1>

<p><strong>Eight messaging, mail and classroom services in one calm Windows app.</strong></p>

<p>
  <a href="CHANGELOG.md#v050"><img alt="Version 0.5.0" src="https://img.shields.io/badge/version-0.5.0-e4dcd0?style=flat-square&labelColor=2b2622"></a>
  <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0078d4?style=flat-square">
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24c8db?style=flat-square">
  <img alt="Svelte 5" src="https://img.shields.io/badge/Svelte-5-ff3e00?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-b7410e?style=flat-square">
  <img alt="WebView2" src="https://img.shields.io/badge/WebView2-Edge-0f6cbd?style=flat-square">
</p>

<p>
  <img src="public/service-icons/telegram.svg" width="28" alt="Telegram" title="Telegram">&nbsp;
  <img src="public/service-icons/discord.svg" width="28" alt="Discord" title="Discord">&nbsp;
  <img src="public/service-icons/whatsapp.svg" width="28" alt="WhatsApp" title="WhatsApp">&nbsp;
  <img src="public/service-icons/classroom.svg" width="28" alt="Google Classroom" title="Google Classroom">&nbsp;
  <img src="public/service-icons/slack.svg" width="28" alt="Slack" title="Slack">&nbsp;
  <img src="public/service-icons/teams.svg" width="28" alt="Microsoft Teams" title="Microsoft Teams">&nbsp;
  <img src="public/service-icons/messenger.svg" width="28" alt="Messenger" title="Messenger">&nbsp;
  <img src="public/service-icons/gmail.svg" width="28" alt="Gmail" title="Gmail">
</p>

<p>
  <a href="#-whats-new-in-v050">What's new</a> ·
  <a href="#-themes">Themes</a> ·
  <a href="#-using-oriole">Using oriole</a> ·
  <a href="#-build-on-windows">Build</a> ·
  <a href="#-troubleshooting">Troubleshooting</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<img src="docs/screenshots/theme-oriole.png" width="880" alt="oriole in its own theme, warm charcoal and soft ivory, showing the service rail on the left and the start screen with a grid of eight services: Telegram, Discord, WhatsApp, Classroom, Slack, Microsoft Teams, Messenger and Gmail">

</div>

<br>

> [!NOTE]
> **Messaging is now oriole.** Install oriole and it offers to remove Messaging. Your sign-ins, settings, theme and downloads come with you the first time oriole opens.

oriole puts the official web apps for Telegram, Discord, WhatsApp, Google Classroom, Slack, Microsoft Teams, Messenger and Gmail side by side in one window. Each service keeps its own sign-in and stays loaded while you switch, so a draft or an open chat is still there when you come back. There are no API keys and no developer accounts. You sign in on each provider's own page, exactly as you would in a browser.

<table>
  <tr>
    <td width="33%" valign="top">
      <h3>🧭 One rail, eight services</h3>
      Switch with a click. Pages stay loaded, with unread badges where the service reports a count. Put the sidebar on the left, top, right or bottom.
    </td>
    <td width="33%" valign="top">
      <h3>🔐 Separate sign-ins</h3>
      Every service has its own persistent profile, so a school Google account and a personal one never mix.
    </td>
    <td width="33%" valign="top">
      <h3>📥 Downloads in place</h3>
      Attachments save to your Downloads folder and appear in a pane with Open and Show in folder.
    </td>
  </tr>
  <tr>
    <td width="33%" valign="top">
      <h3>🎨 Six theme choices</h3>
      oriole, Paper, Lamplight, Graphite and Midnight, or Match Windows. The title bar follows the theme too.
    </td>
    <td width="33%" valign="top">
      <h3>🔔 Quiet alerts</h3>
      Opt-in Windows notifications per service, with the service logo and sound. Clicking one opens the service it came from.
    </td>
    <td width="33%" valign="top">
      <h3>🪟 Tray and startup</h3>
      Close to the tray, start quietly when you sign in to Windows, and preload the chats you choose.
    </td>
  </tr>
</table>

## ✨ What's new in v0.5.0

**Know what's waiting, and update in place.**

| | |
| --- | --- |
| 🟠 **Unread dot** | A small amber dot on the taskbar and tray icons tells you a service has something new. You can turn it off in Settings. |
| ⬆️ **Check for updates** | Find, verify and install a new version from **Settings → About** or the tray menu. This starts with 0.5.0, so install this version by hand once. |
| 📐 **A sidebar that moves** | Put it on the left, top, right or bottom under **Settings → Appearance**. |
| 🎨 **Icons that fill with colour** | A service's icon fills with its colour the first time it opens, and bounces once under the pointer. |
| 🔡 **oriole, in lowercase** | The name is now written the same way everywhere. Your sign-ins, settings and theme stay as they were. |

See the [changelog](CHANGELOG.md#v050) for the details.

## 🎨 Themes

Pick a theme under **Settings → Appearance**. It applies instantly, recolours the title bar, is remembered between launches and loads before the window appears, so there is never a flash of the wrong colours. Switching never reloads a service.

<table>
  <tr>
    <td align="center" colspan="2">
      <img src="docs/screenshots/theme-oriole.png" width="640" alt="oriole theme: warm charcoal with soft ivory text and accents">
      <br><strong>oriole</strong> · warm charcoal and soft ivory, like the app icon. The default.
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/theme-paper.png" alt="Paper theme: warm ivory with terracotta accents">
      <br><strong>Paper</strong> · warm ivory, terracotta accent
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/theme-lamplight.png" alt="Lamplight theme: warm dark graphite with amber accents">
      <br><strong>Lamplight</strong> · warm graphite, amber controls
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/theme-graphite.png" alt="Graphite theme: charcoal background with mint accents">
      <br><strong>Graphite</strong> · charcoal and mint, the default before v0.4.0
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/theme-midnight.png" alt="Midnight theme: deep navy with a sky-blue accent">
      <br><strong>Midnight</strong> · deep navy, sky accent
    </td>
  </tr>
</table>

**Match Windows** follows your Windows light or dark mode, using oriole in dark mode and Paper in light mode, and switches live when Windows does.

<p align="center">
  <img src="docs/screenshots/settings-appearance.png" width="760" alt="The Appearance section of Settings, with a live miniature preview of each of the six theme choices">
</p>

## 🧭 Using oriole

| | |
| --- | --- |
| **Sign in on the provider's page** | oriole shows the official websites in Microsoft Edge WebView2. It needs no developer account, API key or OAuth client file. Google may limit sign-in in embedded browsers ([Google Account Help](https://support.google.com/accounts/answer/7675428)). |
| **Switch freely** | Service pages stay loaded while you move between them or open Settings. A valid provider session survives a full app restart. |
| **Download files in place** | Downloads save to your Windows Downloads folder. The download button on the rail lists them, newest first, with **Open**, **Show in folder** and **Remove from list**. |
| **Keep it running** | Turn on **Close to system tray** to keep oriole running when the window closes. The tray menu offers **Open oriole**, **Check for updates** and **Quit oriole**. |
| **See what's unread** | A small dot sits on the taskbar and tray icons while any service has something new. Turn it off under **Settings → Windows startup and tray**. |
| **Stay up to date** | **Settings → About → Check for updates** finds, verifies and installs a new version. oriole never checks on its own. |
| **Start with Windows** | **Start in the tray when I sign in to Windows** launches oriole quietly, and **Load at sign-in** chooses which services preload. This needs the installed build. |
| **Opt in to alerts** | Turn on **Desktop alerts** per service in Settings. Banners say "New message" unless you turn on **Show sender and message in alerts**. Selecting one restores oriole and opens that service. The service's own notification setting and Windows notification settings must also allow it. |
| **Make it yours** | Choose Match Windows, oriole, Paper, Lamplight, Graphite or Midnight in **Settings → Appearance**, and place the sidebar on the left, top, right or bottom. |

## 🛡️ Privacy and safety

- **Your sessions stay on your PC.** Each service has its own WebView2 profile in your local app data folder. oriole has no server and sends nothing about you anywhere. It contacts GitHub only when you check for updates.
- **Links leave only when you click them.** An external link you click opens in your default browser with the full URL. A page cannot open your browser on its own, and a popup it opens without a click is blocked unless it belongs to the service, such as a sign-in window.
- **Programs are never launched.** `.exe`, `.msi`, `.bat`, `.cmd`, `.ps1`, `.vbs`, `.scr`, `.lnk` and similar downloads only ever open in their folder.
- **Clean file names.** Characters Windows rejects, reserved names such as `CON`, trailing dots and hidden text-direction characters that could disguise an extension are removed. A second copy becomes `report (1).pdf`.
- **Updates are signed.** An update installs only if its signature matches the key built into oriole.
- **The interface never handles file paths.** Open and Show in folder name a download by its id, and the app looks up the path itself.

## 🛠️ Build on Windows

oriole is built with Tauri 2, Rust, Svelte 5 and TypeScript on Microsoft Edge WebView2.

**You need** Node.js, pnpm, the Rust MSVC toolchain ([rustup](https://rustup.rs)), Visual Studio C++ Build Tools and WebView2, which ships with Windows 11.

```powershell
pnpm install --frozen-lockfile
pnpm tauri dev
```

Run the checks, then package the x64 installer from the repository root:

```powershell
pnpm check
pnpm test
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build --no-sign
```

The installer is written to `src-tauri/target/release/bundle/nsis/oriole_0.5.0_x64-setup.exe`. Install that build to use the Windows startup switch. `--no-sign` skips the update signature, which only a published release needs.

### Publishing a release

**Check for updates** reads `latest.json` from the newest GitHub release and installs only a file signed with your key.

1. **Once:** create the key pair, then paste the **public** key (`oriole.key.pub`) into `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`.

   ```powershell
   pnpm tauri signer generate -w "$HOME\.tauri\oriole.key"
   ```

   Keep the private key and its password out of the repository, and back them up. If you lose them, installed copies can never update again.

2. **Each release:** raise the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`, then build with the key. Without the private key, this build fails.

   ```powershell
   $env:TAURI_SIGNING_PRIVATE_KEY = "$HOME\.tauri\oriole.key"
   $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = "your password"
   pnpm tauri build
   ```

   This writes `oriole_<version>_x64-setup.exe` and `oriole_<version>_x64-setup.exe.sig`.

3. **Write `latest.json`** next to them:

   ```powershell
   powershell -ExecutionPolicy Bypass -File scripts/release-manifest.ps1 -Notes "What changed"
   ```

4. **Publish** a GitHub release tagged `v<version>` with the `.exe`, the `.sig` and `latest.json`. Drafts and pre-releases never reach the app.

Versions before 0.5.0 have no updater, so install 0.5.0 by hand once.

<details>
<summary><strong>Project map</strong></summary>

<br>

| Path | What lives there |
| --- | --- |
| `src/App.svelte`, `src/lib/components/shell/` | The shell: service rail, start screen, notices and download toast |
| `src/lib/components/settings/`, `src/lib/components/downloads/` | The Settings and Downloads panes |
| `src/app.css`, `src/lib/theme.svelte.ts` | Theme tokens and the theme store |
| `src/lib/rail.svelte.ts` | The sidebar position store |
| `src-tauri/src/webviews.rs` | Creating, showing and placing service views, and their popups |
| `src-tauri/src/links.rs`, `src-tauri/src/links/windows.rs` | Which links stay in a service, open a file window or go to the browser |
| `src-tauri/src/downloads.rs` | Download naming, history, completion and the Downloads commands |
| `src-tauri/src/services.rs` | The eight services, their URLs and profiles |
| `src-tauri/src/unread.rs`, `src-tauri/src/notifications/` | Unread badges and Windows alerts |
| `src-tauri/src/taskbar.rs` | The unread dot on the taskbar and tray icons |
| `src-tauri/src/desktop.rs`, `src-tauri/src/startup.rs` | Tray, close-to-tray and Windows startup |
| `src-tauri/src/appearance.rs` | The saved theme and sidebar position, and the native title bar colours |
| `src-tauri/src/updates.rs` | Checking for, verifying and installing updates |
| `src-tauri/src/trace.rs` | The opt-in link and download trace |
| `src-tauri/src/migrate.rs` | Moving Messaging's sign-ins, settings and startup entry over to oriole |
| `src-tauri/windows/installer-hooks.nsh` | The installer step that offers to remove Messaging |
| `src/lib/brand.ts`, `src/lib/components/brand/` | The app's name and tagline, and the oriole mark |
| `docs/brand/` | Icon and mark sources, colours and usage rules |
| [`docs/DESIGN.md`](docs/DESIGN.md) | Design rules: motion, loading, the rail, type, corners and contrast |
| `scripts/installer-art.ps1` | Renders the installer's header and sidebar images |
| `scripts/release-manifest.ps1` | Writes `latest.json` for a release |

</details>

## 🩺 Troubleshooting

<details>
<summary><strong>A link, popup or download does not behave as expected</strong></summary>

<br>

oriole can print every popup, navigation and download decision to a console. Debug builds (`pnpm tauri dev`) always do. For an installed build, run it from a terminal with the trace switched on:

```powershell
$env:ORIOLE_DEBUG_LINKS = "1"
& "$env:LOCALAPPDATA\oriole\oriole.exe"
```

Each line starts with `[links]` and names the view, the URL and the decision, for example `-> Create svc-discord-popup-1 (file window)`. `data:` URLs are shortened, and nothing is written to disk. Debug builds also allow DevTools in service views and popups.

</details>

<details>
<summary><strong>Google will not let me sign in</strong></summary>

<br>

Google may block sign-in in embedded browsers, and some schools disable it. Gmail and Classroom then cannot be used inside oriole. See [Google Account Help](https://support.google.com/accounts/answer/7675428).

</details>

<details>
<summary><strong>The startup switch is disabled</strong></summary>

<br>

Windows startup registration only works in the installed build. Build and install `oriole_0.5.0_x64-setup.exe` as shown in [Build on Windows](#-build-on-windows).

</details>

<details>
<summary><strong>oriole says it is moving your sign-ins from Messaging</strong></summary>

<br>

oriole moves Messaging's folders the first time it opens, and it can't while Messaging is running. Right-click Messaging's icon in the tray, choose **Quit**, then open oriole again. Nothing is lost in the meantime: the folders stay exactly where they were until the move succeeds.

</details>

## 📜 Release history

The [changelog](CHANGELOG.md) has every release in full, including the original v0.1 milestones. Versions before v0.4.0 were released as Messaging.

<details>
<summary><strong>v0.4.1</strong> · Design polish</summary>

<br>

**A calmer, steadier oriole.** No new features to learn: the same app, with motion, wording and small details tidied up.

| | |
| --- | --- |
| ⭕ **One loading ring** | The ring from the icon's chat bubble is now the only loading indicator. It appears only if loading takes longer than a moment, so quick opens never flash. |
| 🖱️ **Every click counts** | Settings switches change the moment you click them, even while another one is saving. A failed save puts back only that switch. |
| 🪟 **Feels like Windows** | The title bar dims when oriole is in the background, buttons show the normal arrow pointer, and switching between Paper and a dark theme crossfades instead of flashing. |
| 📄 **Readable details** | Long file names keep their extension, small muted text is easier to read in oriole and Paper, and errors say what failed in plain words, with **Try again** where it helps. |

See the [changelog](CHANGELOG.md#v041) for the details, and [`docs/DESIGN.md`](docs/DESIGN.md) for the design rules behind them.

</details>

<details>
<summary><strong>v0.4.0</strong> · Messaging is now Oriole</summary>

<br>

**Messaging is now Oriole.** Same eight services, with a new name, a new icon and a calmer look.

| | |
| --- | --- |
| 🐦 **The name** | Oriole, everywhere Windows shows it: title bar, taskbar, Start menu, tray, notifications and Apps & features. |
| 🪟 **Its own title bar** | The mark, the name and the open service sit at the top left, above a slightly wider rail. |
| 🪶 **The icon** | A soft ivory bird on a round chat bubble, on a warm charcoal tile, with a tuned version for small sizes such as the tray. |
| 🎨 **The Oriole theme** | Warm charcoal and soft ivory, taken from the icon. It is the new default and Match Windows' dark choice. A theme you already chose is kept. |
| 📦 **Your data comes along** | On first launch Oriole moves Messaging's sign-ins, settings, theme and Downloads list into its own folders, in one step and without copying. If Messaging is still running, Oriole asks you to quit it first. |

See the [changelog](CHANGELOG.md#v040) for the details.

</details>

<details>
<summary><strong>v0.3.3</strong> · Desktop notifications that arrive (released as Messaging)</summary>

<br>

**Desktop notifications that actually arrive.** Discord, WhatsApp, Telegram and Gmail banners now pop up while Messaging is in the background, each with the service's logo and a chat or mail sound. A new Settings switch, off by default, shows the sender and the start of the message. See the [changelog](CHANGELOG.md#v033) for what was wrong.

> [!TIP]
> Some services keep their own notification switch. In Messaging, turn on Discord's **User Settings → Notifications → Enable Desktop Notifications** and Gmail's **Settings → General → Desktop notifications**.

</details>

<details>
<summary><strong>v0.3.2</strong> · Unread badges for more services (released as Messaging)</summary>

<br>

**Unread badges for more services.** The sidebar now shows unread counts for Discord, Gmail work and school accounts, and Slack, as it already did for WhatsApp. Counts over 99 show as **99+**. See the [changelog](CHANGELOG.md#v032) for details.

</details>

<details>
<summary><strong>v0.3.1</strong> · Attachments download when clicked, and a redesigned shell with five themes (released as Messaging)</summary>

<br>

v0.3.1 brings two things: **attachments that download when you click them**, and **a redesigned shell with five themes**.

#### 📎 Attachments download when you click them

In v0.3.0, clicking a PDF or any other attachment in Discord did nothing: no window, no file, no row in the Downloads pane. Now the file saves to your Windows Downloads folder and shows up in the pane, with no stray window left behind. A file the site shows instead of downloading, such as an image, opens in a Messaging window.

```mermaid
flowchart LR
    A["Click an attachment"] --> B{"A real click to the<br/>service's file host?"}
    B -- "no" --> X["Scripted popups stay blocked.<br/>External links open in your browser."]
    B -- "yes" --> C["Hidden Messaging window"]
    C -- "site shows the file" --> D["Window appears<br/>with the document"]
    C -- "site sends a download" --> E["Saving… in Downloads"]
    E -- "file arrives on disk" --> F["✓ Done<br/>window closes"]
```

<details>
<summary><strong>What was wrong, and how it was fixed</strong></summary>

<br>

Two separate faults stacked on top of each other, and fixing them uncovered two more.

| # | What went wrong | How it was fixed |
| :-: | --- | --- |
| 1 | **The click never reached WebView2.** `tauri-plugin-opener` adds a click script to every webview by default, service views included. It cancelled every `target="_blank"` link and tried to pass it to the app over IPC, which service views may not use. Discord attachment links are `target="_blank"` links, so each click was silently dropped. | The script is turned off with `open_js_links_on_click(false)`. The shell never used it, and Messaging routes links with its own rules in `links.rs`. |
| 2 | **The attachment's window was refused.** Discord opens an attachment in a new window on `cdn.discordapp.com`. The popup rules refused windows to file hosts for Discord, WhatsApp and Telegram. | Each service now has a named list of attachment hosts. A deliberate click to one of them, or to a `blob:` file made by the service's own page, opens a hidden service window, shown only if it displays a document. |
| 3 | **Downloads stuck on Saving.** When a window opens only to fetch a file, Chromium closes it and hands the download to the page that opened it. WebView2 then never reports that the download finished. | The hidden window is kept until the file arrives at the path Messaging chose. WebView2 writes to a temporary file and renames it on completion, so the file's arrival marks the download done. The window then closes. |
| 4 | **A second Downloads panel.** WebView2's own Downloads panel opened over the service whenever a download was handed back. | It is closed as soon as it opens. Messaging has its own Downloads pane. |

**How it was found.** v0.3.1 adds a trace of every popup, navigation and download decision. With it switched on, real clicks on attachments in a signed-in Discord showed each fault in turn, starting with a click that produced no event at all. See [Troubleshooting](#-troubleshooting) to switch it on.

**Checked** in signed-in Discord: clicking a file name, clicking its Download icon, saving the same file twice, and saving an archive after Discord's own warning. A Gmail attachment and a WhatsApp document saved from the chat still work. WhatsApp documents that open a window first use the same new path but have not been checked on their own yet.

</details>

#### 🖌️ A calmer, clearer shell

Everything Messaging draws itself has been redesigned. Service pages are untouched and keep their own look.

| Area | What changed |
| --- | --- |
| **Rail** | Clear hover, pressed, selected and focus states, a ring while a service opens, unread badges with a cut-out ring, and a progress ring on Downloads while files are saving. |
| **Start screen** | With nothing selected, a grid of all eight services. Opening a service shows a spinner until its page appears. |
| **Notices** | Errors appear above the page with a **Retry** button. The download strip offers **Open**, **Show in folder** or **Show downloads**, and pauses its 8 second countdown while you hover or focus it. |
| **Settings** | Cards for Appearance, Windows startup and tray, Services and About. Switches respond instantly and roll back if saving fails. |
| **Downloads** | Grouped under Today, Yesterday and Earlier, with file-type icons, relative times, a row menu, and a clear badge on programs, which only ever open in their folder. |

Every pane works from a 520 px window up to full screen. Everything is reachable by keyboard with a visible focus ring, and the shell respects Windows high contrast and reduced-motion settings.

</details>

<details>
<summary><strong>v0.3.0</strong> · Downloads, inside Messaging (released as Messaging)</summary>

<br>

Before v0.3, clicking a download link inside a service did nothing. v0.3.0 saves files straight to your Windows Downloads folder and keeps track of them.

| | What you get |
| --- | --- |
| **Rail button** | A download arrow above the Settings gear, with a badge counting downloads in progress. |
| **Downloads pane** | Opens like Settings, newest first. Each row shows the file name, its service and its state. |
| **Actions** | **Open**, **Show in folder** and **Remove** on every row, plus **Clear finished**. Remove only takes the row off the list. |
| **Finish toast** | A short banner when a file finishes. Click it to open the file. |
| **History** | Saved between launches. A download interrupted by closing the app is marked done if its file arrived, otherwise failed. |

</details>

<details>
<summary><strong>v0.2.1</strong> · External links open in the default browser (released as Messaging)</summary>

<br>

External web links from Discord and the other services open in your Windows default browser with the full URL, while Messaging keeps the current page, its draft and its scroll position. If Discord asks you to confirm a destination, choose **Open Link**.

</details>

<details>
<summary><strong>v0.2.0</strong> · New shell, Settings pane, Messenger and Gmail (released as Messaging)</summary>

<br>

| Area | What changed |
| --- | --- |
| **Window and navigation** | A compact 64 px rail, a native Windows title that follows the selection, and full-name tooltips for mouse and keyboard. |
| **Settings** | A dedicated pane with Windows startup and tray controls plus **Load at sign-in** and **Desktop alerts** switches for each eligible service. **Esc** returns to the service. |
| **Messenger** | [Facebook Messages](https://www.facebook.com/messages/) in its own persistent profile. |
| **Gmail** | [Gmail](https://mail.google.com/) with Google's account chooser, in a profile separate from Classroom's. |

</details>

<details>
<summary><strong>v0.1.0</strong> · The first eight-service build (released as Messaging)</summary>

<br>

See the [v0.1 milestones in the changelog](CHANGELOG.md#v010) and the [v0.1 README](https://github.com/rifatpriyo/clustered/blob/0197ffa/README.md).

</details>

## 📄 License

oriole includes code under the MIT License. Service names and icons belong to their respective owners and are used only to identify each service.
