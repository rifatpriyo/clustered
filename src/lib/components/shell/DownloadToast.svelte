<script lang="ts">
  import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
  import CircleAlertIcon from '@lucide/svelte/icons/circle-alert';
  import XIcon from '@lucide/svelte/icons/x';
  import { Button } from '$lib/components/ui/button';
  import FileName from '$lib/components/downloads/FileName.svelte';
  import type { Download } from '$lib/shell';
  import { windowActive } from '$lib/windowActive.svelte';

  const LIFETIME = 8000;

  let { item, act, dismiss }: { item: Download; act: (item: Download) => void; dismiss: () => void } = $props();

  let actionLabel = $derived(item.state === 'failed' ? 'Show downloads' : item.opensInFolder ? 'Show in folder' : 'Open');

  // A success leaves after 8 s. The countdown pauses while the strip is hovered
  // or has focus, and while Oriole is not the active window. A failure stays
  // until it is dismissed or acted on.
  let hovered = $state(false);
  let focused = $state(false);
  let remaining = LIFETIME;
  let shownId: string | undefined;

  $effect(() => {
    // A new download restarts the countdown; pausing only resumes it.
    if (item.id !== shownId) {
      shownId = item.id;
      remaining = LIFETIME;
    }
    if (item.state === 'failed' || hovered || focused || !windowActive.current) return;
    const started = Date.now();
    const timer = setTimeout(dismiss, remaining);
    return () => {
      clearTimeout(timer);
      remaining = Math.max(1500, remaining - (Date.now() - started));
    };
  });
</script>

<div
  class="toast"
  role="status"
  data-state={item.state}
  onpointerenter={() => (hovered = true)}
  onpointerleave={() => (hovered = false)}
  onfocusin={() => (focused = true)}
  onfocusout={(event) => {
    if (!event.currentTarget.contains(event.relatedTarget as Node | null)) focused = false;
  }}
>
  {#key item.id}
    <div class="content">
      {#if item.state === 'failed'}
        <CircleAlertIcon class="icon failed" size={18} strokeWidth={1.75} aria-hidden="true" />
        <p><span class="lead">Download failed:</span> <strong><FileName name={item.fileName} /></strong></p>
      {:else}
        <CircleCheckIcon class="icon" size={18} strokeWidth={1.75} aria-hidden="true" />
        <p><span class="lead">Downloaded</span> <strong><FileName name={item.fileName} /></strong></p>
      {/if}
      <div class="actions">
        <Button size="sm" class="rounded-full" onclick={() => act(item)}>{actionLabel}</Button>
        <Button variant="ghost" size="icon-sm" class="rounded-full" aria-label="Dismiss" onclick={dismiss}>
          <XIcon aria-hidden="true" />
        </Button>
      </div>
    </div>
  {/key}
</div>

<style>
  .toast {
    background: var(--selected);
    border-bottom: 1px solid var(--selected-border);
  }
  .toast[data-state='failed'] {
    background: var(--card);
    border-bottom-color: var(--border);
  }
  .content {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 44px;
    padding: 6px 8px 6px 16px;
    animation: toast-in var(--duration) var(--ease-out);
  }
  .content :global(.icon) { flex: none; color: var(--primary); }
  .content :global(.icon.failed) { color: var(--destructive); }
  /* The lead stays whole; the file name gives way, keeping its extension. */
  p {
    display: flex;
    flex: 1;
    gap: 0.3em;
    min-width: 0;
    margin: 0;
    white-space: nowrap;
  }
  .lead { flex: none; }
  strong { display: flex; min-width: 0; font-weight: 600; }
  .actions { display: flex; flex: none; align-items: center; gap: 4px; }

  @keyframes toast-in {
    from { opacity: 0; transform: translateY(-4px); }
  }
  @media (prefers-reduced-motion: reduce) {
    @keyframes toast-in { from { opacity: 0; } }
  }
  @media (forced-colors: active) {
    .toast { border-bottom-color: CanvasText; }
  }
</style>
