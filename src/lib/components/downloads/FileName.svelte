<script lang="ts">
  // A file name that, when cut short, loses the middle of its stem and keeps
  // its extension: "Q3 Board Deck — FINAL (rev….pdf". The full text stays in `title`.
  import { splitFileName } from './downloadInfo';

  let { name, title, class: className = '' }: { name: string; title?: string; class?: string } = $props();

  let parts = $derived(splitFileName(name));
</script>

<span class="file-name {className}" title={title ?? name}>
  <span class="stem">{parts.stem}</span>{#if parts.extension}<span class="extension">{parts.extension}</span>{/if}
</span>

<style>
  .file-name {
    display: inline-flex;
    min-width: 0;
    max-width: 100%;
    white-space: nowrap;
  }
  .stem {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .extension { flex: none; }
</style>
