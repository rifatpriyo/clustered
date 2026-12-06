<div align="center">
  <h1>Messaging v0.2.1</h1>
  <p>Eight messaging, mail, and classroom services in one Windows desktop app.</p>
  <p><a href="#whats-new-in-v021">What's new</a> · <a href="#using-messaging">Using Messaging</a> · <a href="#build-on-windows">Build on Windows</a> · <a href="CHANGELOG.md">Changelog</a></p>
  <img src="docs/screenshots/messaging-v0.2.jpg" alt="Messaging v0.2 on Windows with eight service icons, Slack selected, and Slack's official workspace sign-in page" width="880">
</div>

## What's new in v0.2.1

External web links from Discord and the other service views now open in your Windows default browser. If Discord asks you to confirm a destination, choose **Open Link** to continue. The browser receives the full URL, and Messaging keeps the current service page open with its draft and scroll position. Google Drive handles sign-in and file access in the browser. See the [changelog](CHANGELOG.md) for the full development history.

## What's new in v0.2

| Area | What changed |
| --- | --- |
| **Window and navigation** | A 64 px charcoal rail gives the provider page more room. The selected service has a mint marker, the native Windows title follows the selection, and full-name tooltips work with the mouse and keyboard. The service list scrolls in short windows while the Settings gear stays in place. |
| **Settings** | The gear opens a dedicated pane with Windows startup and tray controls plus separate **Load at sign-in** and **Desktop alerts** switches for each eligible service. Controls stack in narrow windows. Press **Esc** to return to the loaded service. |
| **Messenger** | Opens [Facebook Messages](https://www.facebook.com/messages/) in its own persistent profile. Meta handles sign-in and any verification steps. |
| **Gmail** | Opens [Gmail](https://mail.google.com/) using Google's account chooser. Gmail and Classroom use separate profiles, so you can sign in with a personal inbox and a school account independently. |

Messenger and Gmail start with preloading and desktop alerts off. Their unread badges depend on a recognizable title from the service itself. A number in a Gmail subject or a Messenger thread title does not create a badge.

## Using Messaging

**Services** · Telegram, Discord, WhatsApp, Google Classroom, Slack, Microsoft Teams, Messenger, and Gmail.

- **Sign in on the provider's page.** Messaging uses the official websites in WebView2 and requires no developer account, API key, or OAuth client file. Google may limit sign-in in embedded browsers. [Google Account Help](https://support.google.com/accounts/answer/7675428)
- **Switch freely.** Service pages stay loaded while you move between them or open Settings. A valid provider session can survive a full app restart.
- **Choose what runs in the background.** Use **Close to system tray** to keep Messaging running when the window closes. The tray menu offers **Show window** and **Quit**. **Start in the tray when I sign in to Windows** controls Windows startup, and **Load at sign-in** chooses the services preloaded during that quiet launch.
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
pnpm build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build
```

The installer is written to `src-tauri/target/release/bundle/nsis/Messaging_0.2.1_x64-setup.exe`. Install that build to use the Windows startup registration switch.
