# Messaging v0.1

Messaging is a personal Windows 11 desktop app that brings Telegram, Discord, WhatsApp, Google Classroom, Slack, and Microsoft Teams into one window. This is the first version, **v0.1**, packaged as `0.1.0`. It uses Tauri 2, Rust, Svelte 5, TypeScript, pnpm, and Microsoft Edge WebView2.

## Using Messaging

- Pick a service in the sidebar and sign in on its official website. WhatsApp uses its usual phone-linking flow. Classroom opens the official website for courses, assignments, and deadlines. The app requires no API keys or OAuth client files.
- Each service has a separate WebView2 profile. Open tabs stay loaded when you switch services, and sign-ins can survive a full quit while the provider session is valid.
- Unread badges reflect counts reported by Telegram, Discord, WhatsApp, and Microsoft Teams. Slack has no numeric badge. An absent count leaves the badge empty.
- In **Settings**, enable **Desktop alerts** for individual chat services. Eligible website notifications show a generic Windows banner. Clicking a banner restores Messaging and opens the service that sent it. Delivery depends on the website, its notification permission, and Windows notification settings.
- **Close to system tray** keeps the app running when you close the window. Use the tray icon to restore it or choose **Quit** to exit. **Start in the tray when I sign in to Windows** is a separate setting. Under **Preload at sign-in**, choose which chats should load during a quiet startup. These settings start off.

## Development history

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

## Run and build on Windows

The development build uses Node.js, pnpm, Rust with the Windows MSVC toolchain, Visual Studio C++ Build Tools, and WebView2. Run these commands from the repository root in PowerShell.

```powershell
pnpm install --frozen-lockfile
pnpm tauri dev
```

Use these commands to run the checks and build the installer.

```powershell
pnpm check
pnpm build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build
```

The x64 Windows installer is generated at `src-tauri/target/release/bundle/nsis/Messaging_0.1.0_x64-setup.exe`.

Parts of the service registry and webview handling were adapted from Cloister. See [LICENSE-CLOISTER](LICENSE-CLOISTER) for the MIT license and copyright notice.
