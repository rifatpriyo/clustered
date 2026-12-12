// Where the service rail sits. Rust stores the choice beside the theme and this
// file applies it to the shell, as theme.svelte.ts does for the theme.
import { invoke } from '@tauri-apps/api/core';

export const RAIL_POSITIONS = ['left', 'top', 'right', 'bottom'] as const;
export type RailPosition = (typeof RAIL_POSITIONS)[number];

const STORAGE_KEY = 'oriole.rail';

export function isRailPosition(value: unknown): value is RailPosition {
  return RAIL_POSITIONS.includes(value as RailPosition);
}

class RailPositionState {
  current = $state<RailPosition>('left');
  horizontal = $derived(this.current === 'top' || this.current === 'bottom');
  error = $state('');

  /** The last position Rust is known to have. A failed save goes back to it. */
  #saved: RailPosition = 'left';
  #saving = false;
  #queued: RailPosition | undefined;

  /** Applies the cached position before the shell mounts. Rust stays the source of truth. */
  restore() {
    let stored: string | null = null;
    try {
      stored = localStorage.getItem(STORAGE_KEY);
    } catch {
      // The cache only prevents a flash at start-up.
    }
    this.#saved = isRailPosition(stored) ? stored : 'left';
    this.#apply(this.#saved);
  }

  /** Loads the saved position. Returns a cleanup. */
  start() {
    let disposed = false;
    void invoke<{ railPosition: unknown }>('appearance_settings')
      .then(({ railPosition: position }) => {
        if (disposed || this.#saving) return;
        this.#saved = isRailPosition(position) ? position : 'left';
        this.#apply(this.#saved);
      })
      .catch(console.error);
    return () => {
      disposed = true;
    };
  }

  /** Moves the rail at once and saves. Rapid choices keep only the latest. */
  set(position: RailPosition) {
    if (position === this.current) return;
    this.error = '';
    this.#apply(position);
    void this.#persist(position);
  }

  #apply(position: RailPosition) {
    this.current = position;
    document.documentElement.dataset.rail = position;
    try {
      localStorage.setItem(STORAGE_KEY, position);
    } catch {
      // The cache only prevents a flash at start-up.
    }
  }

  async #persist(position: RailPosition) {
    this.#queued = position;
    if (this.#saving) return;
    this.#saving = true;
    try {
      while (this.#queued) {
        const latest = this.#queued;
        this.#queued = undefined;
        try {
          await invoke('set_rail_position', { position: latest });
          this.#saved = latest;
        } catch {
          // A newer choice is about to be saved, so only the last one goes back.
          if (this.#queued) continue;
          this.#apply(this.#saved);
          this.error = 'Could not save the sidebar position.';
        }
      }
    } finally {
      this.#saving = false;
    }
  }
}

export const railPosition = new RailPositionState();
