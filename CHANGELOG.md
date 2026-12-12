# Changelog

Every notable change to oriole (called Messaging before v0.4.0), newest first. Dates are in `YYYY-MM-DD` form.

| Version | Date | Highlights |
| --- | --- | --- |
| [v0.5.0](#v050) | 2026-12-12 | Unread dot on the taskbar, updates from inside the app, a movable sidebar and colour-fill loading |
| [v0.4.1](#v041) | 2026-12-12 | Design polish: calmer motion, one loading ring, switches that never drop a click |
| [v0.4.0](#v040) | 2026-12-11 | Messaging is now Oriole: new name, icon and default theme, with your data carried over |
| [v0.3.3](#v033) | 2026-12-11 | Desktop notifications arrive, with logos, sounds and optional previews |
| [v0.3.2](#v032) | 2026-12-10 | Unread badges for Discord, Gmail work and school accounts, and Slack |
| [v0.3.1](#v031) | 2026-12-10 | Attachments download when clicked · five themes and a redesigned shell |
| [v0.3.0](#v030) | 2026-12-10 | Downloads inside Messaging, with a Downloads pane and history |
| [v0.2.1](#v021) | 2026-12-06 | External links open in the default browser |
| [v0.2.0](#v020) | 2026-12-06 | New shell and Settings pane · Messenger and Gmail |
| [v0.1.0](#v010) | 2026-12-06 | The first eight-service build |

---

## v0.5.0

**2026-12-12** · See what is unread from the taskbar, put the sidebar where you like it, and update from inside the app.

### ✨ What you'll notice

| Where | What changed |
| --- | --- |
| **Loading** | The first time you open a service, its icon turns black and white and fills with its colour over about a second, on the rail and on the start screen. If the service needs longer, the icon gently breathes until it is ready. This replaces the spinning ring, which now only marks files being saved. A service that is already loaded opens at once, as before. With reduced motion on, the colour fades in instead. |
| **Hover** | A service's icon gives one small bounce when the pointer reaches it, on the rail and on the start screen. With reduced motion on, it stays still. |
| **Sidebar position** | The sidebar can sit on the left, top, right or bottom. Choose under **Settings → Appearance**. It moves at once and is remembered between launches. |
| **Start screen** | Scrolls when the window is too short to show every service. |
| **Unread dot** | A small amber dot appears on oriole's taskbar and tray icons while any service has something unread, and goes away once you have read it. A desktop alert from a service that shows no count now marks that service too. Turn the taskbar and tray dot off with **Show an unread dot on the taskbar icon** in Settings. The tray tooltip says how many services have something new. |
| **The name** | oriole is now written in lowercase everywhere: title bar, taskbar, tray, notifications, installer, Start menu and Installed apps. Your sign-ins, settings and theme stay as they were. |
| **Check for updates** | **Settings → About** and the tray menu can now check for a new version, show what changed, then download and install it. oriole closes and reopens by itself. Only updates signed with oriole's own key are installed, and oriole never checks on its own. Versions before 0.5.0 can't do this, so install 0.5.0 by hand once. |

---

## v0.4.1

**2026-12-12** · Design polish. Nothing new to learn: Oriole just feels steadier.

### ✨ What you'll notice

| Where | What changed |
| --- | --- |
| **Loading** | One loading indicator everywhere: the ring from the icon's chat bubble, on rail tiles, the Downloads button, the start screen and the Downloads list. It appears only if loading takes longer than a moment, so quick opens no longer flash. With reduced motion on, it holds still and gently pulses. |
| **Rail** | After the first tooltip, moving down the rail shows each tooltip at once, sliding to the next tile instead of blinking. Unread badges fade in. Buttons show the normal arrow pointer, as in Windows. |
| **Title bar** | Dims when Oriole is in the background, like Windows' own title bars. |
| **Themes** | Switching between Paper and a dark theme crossfades instead of flashing. Muted text in Oriole and Paper is a little brighter, for easier reading at small sizes. Theme cards respond to a press. |
| **Settings** | Switches never ignore a click, even while another one is saving. A failed save puts back only the switch that failed. The Appearance group is a plain card, like the others. If a group fails to load, **Try again** loads it again. If startup registration can't change, **Open Startup apps** takes you straight to the right page in Windows Settings. |
| **Downloads** | Long file names keep their extension visible (`Q3 Board Deck — FINAL (rev….pdf`). Day headings are in sentence case. The list no longer shifts sideways when a scrollbar appears. |
| **Download alerts** | A finished download's notice waits while Oriole is in the background or minimised, so you see it when you come back. A failed download's notice stays until you dismiss it. |
| **Menus and buttons** | Menus open with a quick, smooth curve and close faster than they open. Buttons press in slightly. Switches respond to the pointer. |
| **Errors** | Messages name what failed in plain words, such as "Could not open Telegram." |

---

## v0.4.0

**2026-12-11** · Messaging is now **Oriole**. Same eight services, new name, new icon and a calmer default look. Your sign-ins come with you.

### 🐦 A new name and icon

Oriole is a songbird. The icon is a soft ivory bird perched on a round chat bubble, which doubles as the letter O, on a warm charcoal tile.

| Where | What changed |
| --- | --- |
| **Windows** | The title bar, taskbar, Alt+Tab, Start menu, Apps & features, tray and notification header all say **Oriole** and show the new icon. Sizes of 32 px and below use a tuned version with a bigger glyph. |
| **Tray** | The tray icon uses that small version at the size Windows draws it, so it stays crisp at 100 % and at higher scaling. The menu reads **Open Oriole** and **Quit Oriole**. |
| **Installer** | `Oriole_0.4.0_x64-setup.exe`, with its own icon, header and sidebar. The app installs to `%LOCALAPPDATA%\Oriole` and the program is now `oriole.exe`. |
| **Title bar** | Oriole draws its own title bar: the mark, **Oriole** and the open service or pane on the left, and minimise, maximise and close on the right. Drag it to move the window and double-click it to maximise. Snapping by dragging to a screen edge or with Win+Z still works; the snap layouts flyout that appears over the maximise button is the one thing the native bar had that this one doesn't. |
| **Inside the app** | The mark also appears above **Welcome to Oriole** on the start screen and in Settings → About. Service logos are unchanged. |

### 🎨 The Oriole theme, and a softer shell

| Area | What changed |
| --- | --- |
| **Oriole theme** | Warm charcoal and soft ivory, taken from the icon, with ivory as the only accent. It is the new default, and **Match Windows** now uses it in dark mode (Paper in light mode). If you chose a theme before, you keep it. |
| **Wider rail** | The rail is 72 px wide with 48 px tiles and slightly larger icons. |
| **Corners and rings** | Softer 12 px corners, fully round badges and buttons in the download strip, and round-capped rings while a service opens or files save, echoing the icon's bubble. |
| **Detail** | Lighter 1.75 px line icons, Segoe UI Variable Display for headings, and a soft neutral shadow on menus. Six theme cards in Settings, three across when the window is wide. |

### 📦 Your data moves with you

Nothing to do by hand. The first time Oriole opens, it moves Messaging's settings and every service's sign-in into Oriole's own folders, and removes what Messaging registered with Windows.

| Step | What happens |
| --- | --- |
| **Install** | The installer offers to remove Messaging. It runs Messaging's uninstaller without its delete-app-data option, so sign-ins and settings stay on disk. |
| **First launch** | `%APPDATA%\app.desktop-messaging` and `%LOCALAPPDATA%\app.desktop-messaging` are renamed to the `app.oriole` folders. They are moved in one step, never copied, so a profile can't be half moved. Your theme, switches and Downloads list come along. |
| **Messaging still open** | If a folder can't be moved, usually because Messaging is still running, Oriole explains how to quit Messaging and closes without creating anything. The next launch tries again. |
| **Start at sign-in** | If Messaging started with Windows, Oriole does now, and Windows' Startup apps lists Oriole only. A startup entry you turned off in Task Manager stays off. |
| **Leftovers** | Messaging's notification identity and banner icon are removed. |

### 🔧 Other changes

- The link and download trace is switched on with `ORIOLE_DEBUG_LINKS=1`. `MESSAGING_DEBUG_LINKS=1` still works in this release.
- Windows Settings → System → Notifications lists **Oriole**.

### ✅ Tests

- Folder move: moved, both present, nothing to move, and a failed move that leaves the old folder untouched.
- Startup hand-over: carried over, turned off in Task Manager, left alone outside an installed build, and a failure that keeps Messaging's entry.
- The Oriole theme as the default and as Match Windows' dark choice, its contrast pairs and its title bar colours.
- The app name matches `productName`, and a scan fails on any leftover use of the old name outside the migration code.

---

## v0.3.3

**2026-12-11** · Desktop notifications arrive, and they look like they came from the service.

### 🐛 Fixed: no desktop notifications from any service

Desktop alerts were switched on, but no banner ever appeared. Three separate faults each blocked notifications.

| What went wrong | How it was fixed |
| --- | --- |
| **No service could notify.** A page raises a notification only once the browser allows it, and no service profile had been allowed. Windows had no notification history for Messaging at all. | Each service's own site is granted notification permission when its view opens (`SetPermissionState`), and a permission request from a trusted service origin is allowed. Other sites still have to ask. The **Desktop alerts** switches still decide whether a banner appears. |
| **Pages thought you were always looking.** In WebView2, `document.hasFocus()` follows focus inside Messaging, not whether Messaging is the active window. Chat pages took that to mean the user was reading, so they skipped notifications. WhatsApp also marked new messages read, and sent read receipts, while Messaging was behind another app. | A small page script lets Messaging report when its window is inactive. `hasFocus()` then returns false and the page receives `blur`, as a browser tab does when its window goes to the background. Messaging follows foreground changes with a system hook (`EVENT_SYSTEM_FOREGROUND`), because the main window gets no focus event while keyboard focus is inside a service page. |
| **Plain banners.** Banners showed only the service name and "New message", with no picture and the default sound. | Each banner carries the service's logo, and the developer build registers the Messaging icon. Chats play the Windows chat sound and Gmail plays the mail sound. A page that asks for silence stays silent. |

### ✨ Added: message previews, off by default

**Settings → Show sender and message in alerts** shows who wrote and the start of the message, with "via Discord" (or the service's name) underneath. Previews are cut at 200 characters, and page text is escaped before Windows sees it. It is off by default, because Windows keeps banners in its notification centre where anyone who can see the screen can read them.

### Notes

- Some services have their own switch, saved separately for each place you use them. The Discord inside Messaging had desktop notifications off, even though another Discord had them on. Gmail's desktop notifications are off by default.
- WhatsApp doesn't notify for messages you send yourself, even to your own chat.

**How it was found.** The trace now logs each notification a page raises and each change of Messaging's active state. Test notifications showed what Windows received. With previews off it was "Discord – New message"; with previews on it was the sender, the text and "via Discord". A recorder in the Discord page showed its focus events and that it never tried to notify until its own switch was on.

**Checked** with real messages: Telegram and Discord direct messages showed banners while Messaging was in the background. WhatsApp from a friend and Gmail were not rechecked after the focus fix.

**Tests:** banner text with and without previews, escaping of page text, the icon and sound choice, the preview setting's default, and the focus script.

---

## v0.3.2

**2026-12-10** · The sidebar shows unread counts for more services.

### 🐛 Fixed: unread badges only appeared for WhatsApp

The sidebar reads each service's unread count from its page title. The parser only accepted a few exact title formats, and most services use different ones.

| What went wrong | How it was fixed |
| --- | --- |
| **Discord** writes the current page after its name, as in `(261) Discord \| Friends`. The parser accepted only a bare `Discord`. | Titles that start with `Discord \| ` count too. A leading `•` (unread without a count) shows a dot. |
| **Gmail** work and school accounts end their title with the organisation's mail name, not `Gmail`, and write large counts with a comma, as in `Inbox (1,466)`. | Any product name after the account is accepted, and thousands separators are read when each group has three digits. |
| **Slack** never reported its title, so it could not show a badge. | Slack reports its title. A leading `*` (unread) or `!` (mention) shows a dot, since Slack's title has no number. |
| **Classroom** never reported its title. | It reports its title for tracing. It has no unread count in its title, so it shows no badge. |

A dot is announced to screen readers as "unread messages" instead of "• unread".

**How it was found.** The debug trace now logs each service's title shape, with contact, chat and account names masked as `x`. Reading it showed the formats above.

**Checked** in the running app. The Discord dot and the Slack markers are covered by tests but were not seen in a real title.

**Tests:** Discord titles with a page name, Gmail Workspace titles and grouped thousands, and the Slack markers.

---

## v0.3.1

**2026-12-10** · Attachments download when you click them, and the shell gets a new look.

### 🐛 Fixed: attachments did nothing when clicked

In v0.3.0, clicking an attachment in Discord did nothing. No window opened, no file was saved, and nothing appeared in Downloads. Two faults caused it, and fixing them uncovered two more.

| What went wrong | How it was fixed |
| --- | --- |
| **Clicks were swallowed.** `tauri-plugin-opener` added a click script to every webview, service views included. It cancelled each `target="_blank"` link and sent an IPC call that service views cannot make, so WebView2 never saw the click. | The script is turned off with `open_js_links_on_click(false)`. The shell never used it, and links are routed by `links.rs`. |
| **File windows were refused.** Discord, WhatsApp and Telegram denied every new window to a file host. | Each service has a named list of attachment hosts (`attachment_host`), which `internal_destination` also uses so the two cannot drift. A deliberate click to an attachment host, or to a `blob:` file created by the service's own page (`same_service_blob`), opens a hidden service popup for every service. The popup is shown only if it displays a document. Scripted popups stay blocked. |
| **Downloads stuck on Saving.** Chromium closes a popup that only fetched a file and hands the download to the page that opened it, so WebView2 never reports the download finishing. | The popup is kept hidden until its file arrives at the destination Messaging chose. WebView2 writes to a temporary file and renames it on completion, so the arrival marks the download done, and the popup then closes. If the file never arrives, for example after a network failure, the row is marked failed after six hours or at the next restart. |
| **A second Downloads panel.** WebView2's built-in Downloads flyout opened over the service when a download was handed back. | The flyout is closed as soon as it opens. |

Also in this fix:

- Popups may navigate to their service's own `blob:` files, so WhatsApp's `window.open('')` then `w.location = blobUrl` pattern is no longer cancelled. A pending popup whose first destination is such a file waits for a document or a download instead of closing.
- Hidden popups wait 60 seconds for a document or download instead of 10, since WhatsApp decrypts a file before it opens it.

**How it was found.** A new trace prints every popup, navigation and download decision. Debug builds always print it, and release builds print it when `MESSAGING_DEBUG_LINKS=1` is set. Reading it while clicking attachments in a signed-in Discord showed each fault in turn. Debug builds also enable DevTools in service views and popups.

**Checked** in signed-in Discord: file names, Download icons, the same file twice and an archive. A Gmail attachment and a WhatsApp document saved from the chat still work. WhatsApp documents that open a window first have not been checked on their own.

### ✨ Added: themes and a redesigned shell

- Rebuilt the shell interface with shadcn-svelte components on Tailwind CSS v4 and Lucide icons. Fonts and icons are bundled locally.
- Added the **Graphite**, **Lamplight**, **Midnight** and **Paper** themes and a **Match Windows** option, chosen in Settings → Appearance with live previews. The choice is saved in `appearance.json`, applied before the window is shown, and recolours the native title bar and window background. Service pages are not affected.
- Redesigned the rail with clear hover, pressed, selected, opening and focus states, ringed unread badges and a saving ring on Downloads.
- Added a start screen with all eight services and a spinner while a service opens.
- Errors now appear as an alert above the content with a **Retry** button. The download strip gained **Open**, **Show in folder** or **Show downloads**, and its 8 second countdown pauses on hover or focus.
- Reorganised Settings into Appearance, Windows startup and tray, Services and About. Switches update at once and roll back on failure.
- Downloads are grouped by day, with file-type icons, relative times, a row menu and a program badge. Focus returns to the heading when rows are removed, and **Esc** in a menu closes only the menu.

### 🧪 Tests

- Added `pnpm test` (Vitest) with contrast checks for every theme, and Rust tests for theme persistence.
- New Rust unit tests cover `same_service_blob`, `attachment_host`, `file_destination` and popup navigation.
- The shell was verified under the production CSP in Microsoft Edge and in a custom-protocol build of the app. A Windows high contrast pass on real hardware is still pending.

---

## v0.3.0

**2026-12-10** · Downloads, inside Messaging.

### ✨ Added

- In-app downloads. Files from every service view and service popup save to the Windows Downloads folder instead of doing nothing.
- A Downloads button on the rail, with a badge for downloads in progress, and a Downloads pane listing each file's service and state, with **Open**, **Show in folder**, **Remove** and **Clear finished**.
- A toast when a download finishes. Clicking it opens the file, or opens the pane for a failed download.
- Download history, saved to `downloads.json` in the app data folder so it survives a restart.

### 🔒 Safety

- File names are cleaned for Windows and numbered when already taken (`file (1).pdf`). The Downloads folder is created if missing. `blob:` and `data:` downloads are supported.
- Executable files are only shown in their folder and never opened. Paths are looked up in the backend by download id.

### 🔧 Changed

- Settings and Downloads share one overlay model in the shell. **Esc** closes either pane.

Covered by new unit tests. Live verification in signed-in Gmail, Slack, Discord and WhatsApp was pending at release. Discord, Gmail and WhatsApp were checked for v0.3.1.

---

## v0.2.1

**2026-12-06** · External links open in the default browser.

- Deliberate external web links open in the Windows default browser, including Drive share links and links whose popups receive a URL after opening.
- The running service page and its draft are kept while the browser opens. Provider confirmation, internal navigation, sign-in flows and known attachment routes stay in their existing flow.
- The browser receives the full path, query and fragment. Cancelled prompts and automatic popups do not launch the browser.
- The shared routing was verified in Discord and Telegram WebView2 fixtures. Live signed-in Discord verification was pending at release.

---

## v0.2.0

**2026-12-06** · New shell, Settings pane, Messenger and Gmail.

- **Milestone 11.** Redesigned the Windows shell with a compact service rail, keyboard and mouse tooltips, a native title that follows the selected service, and a dedicated Settings pane. Existing service views stay loaded while Settings is open.
- **Milestone 12.** Added Messenger and Gmail in separate persistent profiles, with independent startup and desktop-alert settings. Gmail and Classroom can use separate Google accounts. The two new services show unread counts when the provider title and page match.

See the [v0.2.0 README](https://github.com/rifatpriyo/clustered/blob/v0.2.0/README.md) for the full release overview and screenshot.

---

## v0.1.0

**2026-12-06** · The first eight-service build.

The original development milestones are reproduced below. The [v0.1 README](https://github.com/rifatpriyo/clustered/blob/0197ffa/README.md) includes the release overview and build instructions.

1. **Telegram.** Built the Windows shell and sidebar. Telegram was the first native child webview, with a stable profile, one view per service, resize-aware positioning, and retry when creation fails. App commands stayed scoped to the local shell.
2. **Discord.** Added a separate profile and a shared Rust service registry. Switching started hiding and showing existing views, so a chat or channel could stay open. The activation code ignores stale requests when a newer sidebar click arrives during loading.
3. **WhatsApp.** Reused the switcher and persistent profiles for the official WhatsApp Web client. WhatsApp handles QR refresh and phone linking in its own page. The three chat tabs can switch without reloading.
4. **Classroom deadlines prototype.** Built a local read-only page with Google Desktop OAuth, a loopback callback, PKCE, and Windows Credential Manager for refresh tokens. It fetched published coursework across active courses, showed upcoming deadlines in local time, and opened assignments in the browser. At this stage the prototype needed a developer OAuth client file in the Windows user profile.
5. **Unread badges.** Added title-change listeners and an in-memory count per service. Hidden views could update their own sidebar buttons. Counts replace earlier values, plain or invalid titles clear the badge, and the parser avoids treating a conversation name such as `Study Group (2026)` as an unread count.
6. **Clickable Windows notifications.** Added per-service opt-in alerts from genuine WebView2 notification events. Banners use the service name and `New message`, and each click targets the service tied to that banner. Alerts are suppressed for the focused service while Messaging is in the foreground.
7. **System tray.** Added optional close-to-tray, **Show window**, **Quit**, and single-instance restore. Restoring keeps the current tab and loaded views. A notification can arrive while the app is hidden and restore it when clicked.
8. **Start at Windows sign-in.** Added current-user startup registration and a quiet `--minimized` launch. An ordinary second launch restores the existing window, and a second quiet launch leaves it as it was.
9. **Classroom moved to the official website.** The Connect flow was reworked to use build-time app configuration. A subsequent pass replaced the local deadlines page and OAuth integration with a browser shortcut, then moved Classroom into its own persistent in-app webview. The current app opens the official Classroom site in Messaging and builds without Google credentials. Google or a school can still block embedded sign-in.
10. **Slack and Microsoft Teams.** Added both official clients after Classroom, with separate persistent profiles and same-profile authentication popups. Added opt-in Windows alerts and startup preloads. Teams can report unread counts from its chat pages, and Slack’s badge stays empty.
