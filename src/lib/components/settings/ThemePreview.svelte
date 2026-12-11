<script lang="ts">
  import type { ThemeId } from '$lib/theme.svelte';

  // A miniature shell drawn with the theme's own tokens.
  let { theme, class: className = '' }: { theme: ThemeId; class?: string } = $props();
</script>

<div data-theme={theme} class="preview {className}" aria-hidden="true">
  <div class="rail">
    <span class="tile selected"></span>
    <span class="tile"></span>
    <span class="tile"></span>
  </div>
  <div class="panel">
    <span class="line wide"></span>
    <span class="line"></span>
    <span class="button"></span>
  </div>
</div>

<style>
  .preview {
    display: grid;
    grid-template-columns: 22px 1fr;
    height: 100%;
    background: var(--background);
    color: var(--foreground);
  }
  .rail {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding-top: 7px;
    background: var(--rail);
    box-shadow: inset -1px 0 var(--border);
  }
  .tile {
    position: relative;
    width: 12px;
    height: 12px;
    border-radius: 4px;
    background: var(--muted);
  }
  .tile.selected {
    background: var(--selected);
    outline: 1px solid var(--selected-border);
  }
  .tile.selected::before {
    content: '';
    position: absolute;
    left: -5px;
    top: 2px;
    width: 2px;
    height: 8px;
    border-radius: 0 1px 1px 0;
    background: var(--primary);
  }
  .panel {
    display: flex;
    flex-direction: column;
    gap: 5px;
    margin: 8px;
    padding: 8px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--card);
  }
  .line {
    width: 55%;
    height: 4px;
    border-radius: 2px;
    background: var(--muted-foreground);
  }
  .line.wide {
    width: 80%;
    background: var(--foreground);
  }
  .button {
    width: 34px;
    height: 9px;
    margin-top: auto;
    border-radius: 999px;
    background: var(--primary);
  }

  @media (forced-colors: active) {
    .tile.selected::before, .button { background: Highlight; }
  }
</style>
