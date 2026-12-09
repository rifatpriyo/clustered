# Changelog

## v0.3.0

- Added in-app downloads. Files from every service view and service popup save to the Windows Downloads folder instead of doing nothing.
- Added a Downloads button to the rail, with a badge for downloads in progress, and a Downloads pane listing each file's service and state, with Open, Show in folder, Remove and Clear finished.
- Added a toast when a download finishes. Clicking it opens the file, or opens the pane for a failed download.
- File names are cleaned for Windows and numbered when already taken (`file (1).pdf`). The Downloads folder is created if missing. blob: and data: downloads are supported.
- Executable files are only shown in their folder and never opened. Paths are looked up in the backend by download id.
- Download history is saved to `downloads.json` in the app data folder and survives a restart.
- Settings and Downloads now share one overlay model in the shell. **Esc** closes either pane.
- Covered by new unit tests. Live verification in signed-in Gmail, Slack, Discord and WhatsApp is pending.

## v0.2.1

- Open deliberate external web links in the Windows default browser, including Drive share links and links whose popups receive a URL after opening.
- Preserve the running service page and its draft while the browser opens. Keep provider confirmation, internal navigation, sign-in flows, and known attachment routes in their existing flow.
- Keep the full path, query, and fragment in the browser handoff. Cancelled prompts and automatic popups do not launch the browser.
- Verified the shared routing in Discord and Telegram WebView2 fixtures. Live signed-in Discord verification is pending.

## v0.2.0

- **Milestone 11.** Redesigned the Windows shell with a compact service rail, keyboard and mouse tooltips, a native title that follows the selected service, and a dedicated Settings pane. Existing service views stay loaded while Settings is open.
- **Milestone 12.** Added Messenger and Gmail in separate persistent profiles, with independent startup and desktop-alert settings. Gmail and Classroom can use separate Google accounts. The two new services show unread counts when the provider title and page match.

See the [v0.2.0 README](https://github.com/rifatpriyo/clustered/blob/v0.2.0/README.md) for the full release overview and screenshot.

## v0.1.0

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
