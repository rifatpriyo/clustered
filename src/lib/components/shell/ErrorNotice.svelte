<script lang="ts">
  import CircleAlertIcon from '@lucide/svelte/icons/circle-alert';
  import XIcon from '@lucide/svelte/icons/x';
  import { Button } from '$lib/components/ui/button';

  // Drawn above the content area, so it pushes the service page down instead of hiding under it.
  let { message, retry, dismiss }: { message: string; retry?: () => void; dismiss: () => void } = $props();
</script>

<div class="notice" role="alert">
  <div class="content">
    <CircleAlertIcon class="icon" size={18} strokeWidth={1.75} aria-hidden="true" />
    <p>{message}</p>
    <div class="actions">
      {#if retry}
        <Button variant="outline" size="sm" class="rounded-full" onclick={retry}>Retry</Button>
      {/if}
      <Button variant="ghost" size="icon-sm" class="rounded-full" aria-label="Dismiss" onclick={dismiss}>
        <XIcon aria-hidden="true" />
      </Button>
    </div>
  </div>
</div>

<style>
  .notice {
    background: color-mix(in srgb, var(--destructive) 8%, var(--card));
    border-bottom: 1px solid color-mix(in srgb, var(--destructive) 35%, var(--border));
  }
  .content {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 44px;
    padding: 6px 8px 6px 16px;
    animation: notice-in var(--duration) var(--motion-ease);
  }
  .content :global(.icon) { flex: none; color: var(--destructive); }
  p {
    flex: 1;
    min-width: 0;
    margin: 0;
    color: var(--foreground);
    overflow-wrap: anywhere;
  }
  .actions { display: flex; flex: none; align-items: center; gap: 4px; }

  @keyframes notice-in {
    from { opacity: 0; transform: translateY(-4px); }
  }
  @media (prefers-reduced-motion: reduce) {
    @keyframes notice-in { from { opacity: 0; } }
  }
  @media (forced-colors: active) {
    .notice { border-bottom-color: CanvasText; }
    .content :global(.icon) { color: CanvasText; }
  }
</style>
