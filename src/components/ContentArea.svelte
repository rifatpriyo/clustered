<!--
  Measurement and resize lifecycle adapted from Cloister's ContentArea.svelte.
  Copyright (c) 2026 Muntahi Safwan. See LICENSE-CLOISTER.
-->
<script module lang="ts">
  export type ContentBounds = { x: number; y: number; width: number; height: number };
</script>

<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import type { Snippet } from 'svelte';

  let { children }: { children: Snippet } = $props();
  let area: HTMLElement | undefined = $state();

  export function getBounds(): ContentBounds | undefined {
    if (!area) return;
    const rect = area.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;
    return { x: rect.left, y: rect.top, width: rect.width, height: rect.height };
  }

  $effect(() => {
    if (!area) return;

    let queued: ContentBounds | undefined;
    let reporting = false;

    async function report() {
      const bounds = getBounds();
      if (!bounds) return;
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

    const observer = new ResizeObserver(report);
    observer.observe(area);
    window.addEventListener('resize', report);
    void report();
    return () => {
      observer.disconnect();
      window.removeEventListener('resize', report);
      queued = undefined;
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
    background: #edf1f4;
    font-size: 0.875rem;
  }
</style>
