// Theme choice, resolution and persistence. Rust stores the choice and this
// file applies it to the shell.
import { invoke } from '@tauri-apps/api/core';
import { APP_NAME } from './brand';

export const THEMES = ['graphite', 'lamplight', 'midnight', 'paper'] as const;
export type ThemeId = (typeof THEMES)[number];
export type ThemeChoice = ThemeId | 'system';

export const THEME_OPTIONS: { id: ThemeChoice; name: string; description: string }[] = [
  { id: 'system', name: 'Match Windows', description: 'Follows your Windows light or dark mode' },
  { id: 'graphite', name: 'Graphite', description: 'Charcoal and mint' },
  { id: 'lamplight', name: 'Lamplight', description: 'Warm graphite, amber controls, soft ivory text' },
  { id: 'midnight', name: 'Midnight', description: 'Deep navy, sky accent' },
  { id: 'paper', name: 'Paper', description: 'Warm ivory, terracotta accent' },
];

const STORAGE_KEY = 'oriole.theme';
/** The key Messaging used before v0.4.0. Read once, then removed. */
const LEGACY_STORAGE_KEY = 'messaging.theme';
const darkQuery = '(prefers-color-scheme: dark)';

export function isThemeChoice(value: unknown): value is ThemeChoice {
  return value === 'system' || THEMES.includes(value as ThemeId);
}

export function resolveTheme(choice: ThemeChoice, windowsDark: boolean): ThemeId {
  if (choice !== 'system') return choice;
  return windowsDark ? 'graphite' : 'paper';
}

function applyTheme(theme: ThemeId) {
  document.documentElement.dataset.theme = theme;
  try {
    localStorage.setItem(STORAGE_KEY, theme);
  } catch {
    // The cache only prevents a flash at start-up.
  }
}

/** Applies the last resolved theme before the shell mounts. Rust stays the source of truth. */
export function applyStoredTheme() {
  let stored: string | null = null;
  try {
    stored = localStorage.getItem(STORAGE_KEY);
    if (stored === null) {
      stored = localStorage.getItem(LEGACY_STORAGE_KEY);
      if (stored !== null) {
        localStorage.setItem(STORAGE_KEY, stored);
        localStorage.removeItem(LEGACY_STORAGE_KEY);
      }
    }
  } catch {
    stored = null;
  }
  document.documentElement.dataset.theme = THEMES.includes(stored as ThemeId) ? stored! : 'graphite';
}

class ThemeState {
  choice = $state<ThemeChoice>('graphite');
  windowsDark = $state(true);
  error = $state('');
  resolved = $derived(resolveTheme(this.choice, this.windowsDark));

  #saving = false;
  #queued: ThemeChoice | undefined;

  /** Loads the saved choice and follows Windows light/dark changes. Returns a cleanup. */
  start() {
    const media = matchMedia(darkQuery);
    this.windowsDark = media.matches;
    const onChange = (event: MediaQueryListEvent) => {
      this.windowsDark = event.matches;
      applyTheme(this.resolved);
      // Recolour the native caption, which Rust resolves from the registry.
      if (this.choice === 'system') this.#persist('system');
    };
    media.addEventListener('change', onChange);

    let disposed = false;
    void invoke<{ theme: unknown }>('appearance_settings')
      .then(({ theme }) => {
        if (disposed || this.#saving) return;
        this.choice = isThemeChoice(theme) ? theme : 'graphite';
        applyTheme(this.resolved);
      })
      .catch(() => {
        if (!disposed) applyTheme(this.resolved);
      });

    return () => {
      disposed = true;
      media.removeEventListener('change', onChange);
    };
  }

  /** Applies a choice immediately and saves it. Rapid choices keep only the latest. */
  set(choice: ThemeChoice) {
    this.choice = choice;
    this.error = '';
    applyTheme(this.resolved);
    this.#persist(choice);
  }

  async #persist(choice: ThemeChoice) {
    this.#queued = choice;
    if (this.#saving) return;
    this.#saving = true;
    try {
      while (this.#queued) {
        const latest = this.#queued;
        this.#queued = undefined;
        try {
          await invoke('set_theme', { theme: latest });
        } catch {
          this.error = `Could not save the theme. It applies until ${APP_NAME} restarts.`;
        }
      }
    } finally {
      this.#saving = false;
    }
  }
}

export const theme = new ThemeState();
