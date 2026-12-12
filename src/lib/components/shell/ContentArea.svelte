<!--
  Measures the service area and reports its bounds when the window resizes.
  Copyright (c) 2026 Muntahi Safwan. See LICENSE-CLOISTER.
-->
<script module lang="ts">
  export type ContentBounds = { x: number; y: number; width: number; height: number; revision: number };
  let revision = 0;
</script>

<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import type { Snippet } from 'svelte';

  let { children }: { children: Snippet } = $props();
  let area: HTMLElement | undefined = $state();

  let reportBounds: (() => void) | undefined;

  /** Sends the bounds again. Needed after the area moves without changing size. */
  export function report() {
    reportBounds?.();
  }

  export function getBounds(): ContentBounds | undefined {
    if (!area) return;
    const rect = area.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;
    revision = Math.max(revision + 1, Date.now());
    return { x: rect.left, y: rect.top, width: rect.width, height: rect.height, revision };
  }

  $effect(() => {
    if (!area) return;

    let queued: ContentBounds | undefined;
    let reporting = false;
    let disposed = false;

    async function send() {
      const bounds = getBounds();
      if (!bounds || disposed) return;
      queued = bounds;
      if (reporting) return;

      // Keep only the latest measurement while the previous update is in flight.
      reporting = true;
      try {
        while (queued) {
          const latest = queued;
          queued = undefined;
          try {
            await invoke('set_content_bounds', { bounds: latest });
          } catch (error) {
            console.error('Could not resize the active service:', error);
          }
        }
      } finally {
        reporting = false;
      }
    }

    const observer = new ResizeObserver(send);
    observer.observe(area);
    window.addEventListener('resize', send);
    const shell = getCurrentWindow();
    const listeners = [shell.onMoved(send), shell.onScaleChanged(send)];
    for (const listener of listeners) {
      void listener.catch(console.error);
    }
    reportBounds = () => void send();
    void send();
    return () => {
      disposed = true;
      reportBounds = undefined;
      observer.disconnect();
      window.removeEventListener('resize', send);
      queued = undefined;
      for (const listener of listeners) {
        void listener.then((unlisten) => unlisten(), () => {});
      }
    };
  });
</script>

<main bind:this={area}>
  {@render children()}
</main>

<style>
  main {
    position: relative;
    display: grid;
    min-width: 0;
    min-height: 0;
    place-items: center;
    background: var(--background);
  }
</style>
