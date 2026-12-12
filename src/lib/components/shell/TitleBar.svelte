<script lang="ts">
  // Oriole's own title bar: the mark, the name and the open pane on the left,
  // window buttons on the right. The rest of the bar drags the window, and a
  // double-click maximises it, as a native caption does.
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { onMount } from 'svelte';
  import { APP_NAME } from '$lib/brand';
  import OrioleMark from '$lib/components/brand/OrioleMark.svelte';
  import { windowActive } from '$lib/windowActive.svelte';

  let { pane }: { pane: string | null } = $props();

  const appWindow = getCurrentWindow();
  let maximized = $state(false);

  onMount(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    const sync = () => void appWindow.isMaximized().then((value) => (maximized = value)).catch(() => {});
    sync();
    void appWindow.onResized(sync).then((stop) => {
      if (disposed) stop();
      else unlisten = stop;
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  });
</script>

<header class="titlebar" data-tauri-drag-region="deep" data-active={windowActive.current}>
  <div class="brand">
    <OrioleMark size={20} class="mark" />
    <span class="name">{APP_NAME}</span>
    {#if pane}
      <span class="divider" aria-hidden="true"></span>
      <span class="pane">{pane}</span>
    {/if}
  </div>

  <div class="controls">
    <button type="button" aria-label="Minimise" title="Minimise" onclick={() => void appWindow.minimize()}>
      <span aria-hidden="true">&#xE921;</span>
    </button>
    <button
      type="button"
      aria-label={maximized ? 'Restore' : 'Maximise'}
      title={maximized ? 'Restore' : 'Maximise'}
      onclick={() => void appWindow.toggleMaximize()}
    >
      <span aria-hidden="true">{maximized ? '' : ''}</span>
    </button>
    <button type="button" class="close" aria-label="Close" title="Close" onclick={() => void appWindow.close()}>
      <span aria-hidden="true">&#xE8BB;</span>
    </button>
  </div>
</header>

<style>
  .titlebar {
    display: flex;
    align-items: stretch;
    justify-content: space-between;
    height: var(--titlebar-height);
    background: var(--rail);
    border-bottom: 1px solid var(--border);
    user-select: none;
    -webkit-user-select: none;
    --caption-text: var(--foreground);
    --caption-mark: var(--primary);
  }
  /* In the background the caption dims, as Windows' own captions do. */
  .titlebar[data-active='false'] {
    --caption-text: var(--muted-foreground);
    --caption-mark: var(--muted-foreground);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 9px;
    min-width: 0;
    /* Centres the mark over the rail below it. */
    padding-inline-start: calc((var(--rail-width) - 13px) / 2);
  }
  /* With the rail on another side there is nothing below to centre over. */
  :global(html:not([data-rail='left'])) .brand {
    padding-inline-start: 14px;
  }
  .brand :global(.mark) {
    color: var(--caption-mark);
    transition: color var(--duration-fast) ease;
  }
  .name {
    color: var(--caption-text);
    transition: color var(--duration-fast) ease;
    font-family: var(--font-display);
    font-size: var(--text-body);
    font-weight: 600;
    letter-spacing: 0;
  }
  .divider {
    flex: none;
    width: 1px;
    height: 14px;
    margin-inline: 3px;
    background: var(--selected-border);
  }
  .pane {
    overflow: hidden;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .controls { display: flex; flex: none; }
  .controls button {
    display: grid;
    place-items: center;
    width: 46px;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--caption-text);
    /* Windows' own caption glyphs, installed with Windows; nothing is downloaded. */
    font: 10px 'Segoe Fluent Icons', 'Segoe MDL2 Assets';
    cursor: default;
    /* Colour only, even when pressed, as Windows' own caption buttons are. */
    transition:
      background-color var(--duration-fast) ease,
      border-color var(--duration-fast) ease,
      color var(--duration-fast) ease;
  }
  @media (hover: hover) and (pointer: fine) {
    .controls button:hover { background: var(--accent); }
    .controls .close:hover { background: #c42b1c; color: #ffffff; }
  }
  .controls button:active { background: var(--selected); }
  .controls .close:active { background: #b22a1b; color: #ffffff; }
  .controls button:focus-visible { outline: 2px solid var(--ring); outline-offset: -2px; }

  @media (forced-colors: active) {
    .titlebar { border-bottom-color: CanvasText; }
    .brand :global(.mark) { color: CanvasText; }
    .controls button { color: ButtonText; }
    .controls button:hover, .controls .close:hover { background: Highlight; color: HighlightText; forced-color-adjust: none; }
  }
</style>
