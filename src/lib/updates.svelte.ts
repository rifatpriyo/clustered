// Checking for, downloading and installing a new version. Rust does the work
// (updates.rs). The state lives here so it survives closing Settings.
import { invoke } from '@tauri-apps/api/core';

export type UpdateInfo = {
  available: boolean;
  current: string;
  version: string | null;
  /** The release notes, as plain text. Never render them as HTML. */
  notes: string | null;
  date: string | null;
};
export type UpdateProgress = { downloaded: number; total: number | null };

type Phase = 'idle' | 'checking' | 'current' | 'available' | 'downloading' | 'installing' | 'error';

class Updates {
  phase = $state<Phase>('idle');
  info = $state<UpdateInfo>();
  progress = $state<UpdateProgress>({ downloaded: 0, total: null });
  error = $state('');
  /** Set when the tray asked for the check, so About scrolls into view. */
  revealing = $state(false);
  busy = $derived(this.phase === 'checking' || this.phase === 'downloading' || this.phase === 'installing');

  #failed: 'check' | 'install' = 'check';

  async check({ reveal = false } = {}) {
    if (reveal) this.revealing = true;
    if (this.busy) return;
    this.phase = 'checking';
    try {
      this.info = await invoke<UpdateInfo>('check_for_update');
      this.phase = this.info.available ? 'available' : 'current';
    } catch (cause) {
      this.#fail('check', cause);
    }
  }

  async install() {
    if (this.busy) return;
    this.progress = { downloaded: 0, total: null };
    this.phase = 'downloading';
    try {
      // On success this never answers: the installer closes the app.
      await invoke('install_update');
    } catch (cause) {
      this.#fail('install', cause);
    }
  }

  retry() {
    return this.#failed === 'install' ? this.install() : this.check();
  }

  downloaded(progress: UpdateProgress) {
    if (this.phase === 'downloading') this.progress = progress;
  }

  installing() {
    if (this.phase === 'downloading') this.phase = 'installing';
  }

  #fail(step: 'check' | 'install', cause: unknown) {
    this.#failed = step;
    this.error = cause instanceof Error ? cause.message : String(cause);
    this.phase = 'error';
  }
}

export const updates = new Updates();
