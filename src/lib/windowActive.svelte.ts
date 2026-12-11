// Whether Oriole is the active window, as Windows sees it.
//
// document.hasFocus() and focus events can't tell: when keyboard focus is
// inside a service page it lives in WebView2's own window, so the shell gets
// no focus event when people switch apps. Rust follows the foreground window
// (focus.rs) and sends `window-active` whenever it changes.
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWebview } from '@tauri-apps/api/webview';

class WindowActive {
  #active = $state(true);
  #started = false;

  /** True while Oriole is the foreground window. Subscribes on first read and stays subscribed. */
  get current() {
    this.#start();
    return this.#active;
  }

  #start() {
    if (this.#started) return;
    this.#started = true;
    let heard = false;
    void getCurrentWebview()
      .listen<boolean>('window-active', ({ payload }) => {
        heard = true;
        this.#active = payload;
      })
      .catch(() => {});
    void invoke<boolean>('is_window_active')
      .then((value) => {
        // An event that arrived first is newer than this answer.
        if (!heard) this.#active = value;
      })
      .catch(() => {});
  }
}

export const windowActive = new WindowActive();
