<script lang="ts">
  // Check for updates, in About. Rust finds, verifies and installs the update.
  import { tick } from 'svelte';
  import { APP_NAME } from '$lib/brand';
  import ProgressRing from '$lib/components/brand/ProgressRing.svelte';
  import { Button } from '$lib/components/ui/button';
  import { megabytes } from '$lib/updateProgress';
  import { updates } from '$lib/updates.svelte';

  let root: HTMLDivElement | undefined = $state();
  let actions: HTMLDivElement | undefined = $state();
  let notes: HTMLParagraphElement | undefined = $state();
  let notesWidth = $state(0);
  let expanded = $state(false);
  let clipped = $state(false);

  let phase = $derived(updates.phase);
  let total = $derived(updates.progress.total);

  // The tray's Check for updates opens Settings at its top. Bring About into
  // view, and again once the answer has made it taller.
  $effect(() => {
    const checking = phase === 'checking';
    if (!updates.revealing || !root) return;
    (root.closest('section') ?? root).scrollIntoView({ block: 'start' });
    if (!checking) updates.revealing = false;
  });

  // Offer Show all only when the notes are longer than the space they get.
  $effect(() => {
    void notesWidth;
    if (notes && !expanded) clipped = notes.scrollHeight > notes.clientHeight + 1;
  });

  // The pressed button is disabled or replaced while this runs. If that lost
  // the keyboard focus, hand it to the next action.
  async function run(action: () => Promise<void>) {
    expanded = false;
    await action();
    await tick();
    const focused = document.activeElement;
    if (!focused || focused === document.body || focused.matches(':disabled')) {
      actions?.querySelector<HTMLButtonElement>('button:not(:disabled)')?.focus({ preventScroll: true });
    }
  }
</script>

<div class="update" bind:this={root}>
  <div class="line">
    {#if phase !== 'downloading' && phase !== 'installing'}
      <div class="actions" bind:this={actions}>
        {#if phase === 'available'}
          <Button size="sm" onclick={() => run(() => updates.install())}>Download and install</Button>
        {:else if phase === 'error'}
          <Button variant="secondary" size="sm" onclick={() => run(() => updates.retry())}>Try again</Button>
        {:else}
          <Button variant="secondary" size="sm" disabled={phase === 'checking'} onclick={() => run(() => updates.check())}>
            {#if phase === 'checking'}
              <ProgressRing size={14} /> Checking…
            {:else}
              Check for updates
            {/if}
          </Button>
        {/if}
      </div>
    {/if}
    <!-- The sizes change many times a second, so screen readers get them from the progress bar instead. -->
    <p class="status" class:error={phase === 'error'} aria-live="polite">
      {#if phase === 'checking'}
        <span class="sr-only">Checking for updates…</span>
      {:else if phase === 'current'}
        You have the latest version.
      {:else if phase === 'available'}
        Version {updates.info?.version} is available.
      {:else if phase === 'downloading'}
        Downloading… <span class="size" aria-hidden="true">{megabytes(updates.progress.downloaded, total)}</span>
      {:else if phase === 'installing'}
        Installing… {APP_NAME} will reopen in a moment.
      {:else if phase === 'error'}
        {updates.error}
      {/if}
    </p>
    {#if phase === 'installing' || (phase === 'downloading' && !total)}
      <ProgressRing size={14} />
    {/if}
  </div>

  {#if phase === 'downloading' && total}
    <progress aria-label="Update download" value={updates.progress.downloaded} max={total}></progress>
  {/if}

  {#if phase === 'available'}
    {#if updates.info?.notes}
      <!-- Plain text on purpose. Release notes are never rendered as HTML. -->
      <p id="update-notes" class="notes" class:expanded bind:this={notes} bind:clientWidth={notesWidth}>{updates.info.notes}</p>
      {#if clipped}
        <Button variant="ghost" size="sm" aria-expanded={expanded} aria-controls="update-notes"
          onclick={() => (expanded = !expanded)}>
          {expanded ? 'Show less' : 'Show all'}
        </Button>
      {/if}
    {/if}
    <p class="hint">{APP_NAME} will close, install the update and reopen. Your sign-ins stay.</p>
  {/if}
</div>

<style>
  .update { margin-bottom: 12px; }
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 12px;
    min-height: 32px;
  }
  p {
    margin: 0;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
    overflow-wrap: anywhere;
  }
  .status { min-width: 0; color: var(--foreground); }
  .status.error { color: var(--destructive); }
  .size { font-variant-numeric: tabular-nums; }
  .notes {
    display: -webkit-box;
    max-width: 65ch;
    margin-top: 8px;
    overflow: hidden;
    white-space: pre-line;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 4;
    line-clamp: 4;
  }
  .notes.expanded { display: block; -webkit-line-clamp: none; line-clamp: none; }
  .hint { max-width: 65ch; margin-top: 8px; text-wrap: pretty; }

  progress {
    display: block;
    width: 100%;
    height: 6px;
    margin-top: 8px;
    overflow: hidden;
    appearance: none;
    border: 0;
    border-radius: 3px;
    background: var(--muted);
  }
  progress::-webkit-progress-bar { background: transparent; }
  progress::-webkit-progress-value { border-radius: 3px; background: var(--primary); }

  @media (forced-colors: active) {
    progress { forced-color-adjust: none; border: 1px solid CanvasText; background: Canvas; }
    progress::-webkit-progress-value { background: Highlight; }
  }
</style>
