<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { serviceIcon, type Download, type Service } from '$lib/shell';

  let { open, downloads, services }: { open: boolean; downloads: Download[]; services: Service[] } = $props();
  let heading: HTMLHeadingElement | undefined = $state();
  let error = $state('');

  let finished = $derived(downloads.some((item) => item.state !== 'saving'));
  const time = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });

  $effect(() => {
    heading?.focus({ preventScroll: true });
  });

  $effect(() => {
    if (!open) error = '';
  });

  function serviceName(item: Download) {
    return services.find((service) => service.id === item.serviceId)?.name ?? item.serviceId;
  }

  function status(item: Download) {
    switch (item.state) {
      case 'saving': return 'Downloading…';
      case 'failed': return 'Failed';
      case 'done': return item.finishedAt ? time.format(item.finishedAt) : 'Done';
    }
  }

  async function run(command: string, args: Record<string, unknown> = {}) {
    error = '';
    try {
      await invoke(command, args);
    } catch (cause) {
      error = String(cause);
    }
  }
</script>

{#if open}
  <div class="downloads">
    <div class="downloads-inner">
      <div class="title">
        <h1 tabindex="-1" bind:this={heading}>Downloads</h1>
        <button type="button" class="action" disabled={!finished}
          onclick={() => run('clear_finished_downloads')}>Clear finished</button>
      </div>

      {#if error}
        <p class="error" role="alert">{error}</p>
      {/if}

      {#if downloads.length}
        <ul class="group" aria-label="Downloads, newest first">
          {#each downloads as item (item.id)}
            <li class="row" data-state={item.state}>
              <span class="indicator" role="img" aria-label={item.state === 'saving' ? 'Downloading' : item.state === 'done' ? 'Done' : 'Failed'}>
                {#if item.state === 'saving'}
                  <span class="spinner"></span>
                {:else if item.state === 'done'}
                  <svg viewBox="0 0 16 16" aria-hidden="true"><path d="m3.5 8.5 3 3 6-7" /></svg>
                {:else}
                  <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 4v5M8 11.5v.5" /></svg>
                {/if}
              </span>
              <div class="details">
                <span class="name" title={item.path}>{item.fileName}</span>
                <span class="meta">
                  <img src={serviceIcon(item.serviceId)} alt="" width="14" height="14" />
                  {serviceName(item)} · <span class="status">{status(item)}</span>
                  {#if item.opensInFolder && item.state === 'done'}
                    · Programs open in their folder
                  {/if}
                </span>
              </div>
              <div class="buttons">
                {#if !item.opensInFolder}
                  <button type="button" class="action" disabled={item.state !== 'done'}
                    aria-label={`Open ${item.fileName}`}
                    onclick={() => run('open_download', { id: item.id })}>Open</button>
                {/if}
                <button type="button" class="action" disabled={item.state !== 'done'}
                  aria-label={`Show ${item.fileName} in folder`}
                  onclick={() => run('reveal_download', { id: item.id })}>Show in folder</button>
                <button type="button" class="action" disabled={item.state === 'saving'}
                  aria-label={`Remove ${item.fileName} from the list`}
                  title="Remove from the list. The file stays on disk."
                  onclick={() => run('remove_download', { id: item.id })}>Remove</button>
              </div>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="empty">Files you download from your services appear here and are saved to your Downloads folder.</p>
      {/if}
    </div>
  </div>
{/if}

<style>
  .downloads {
    position: absolute;
    inset: 0;
    overflow: auto;
    scrollbar-width: thin;
    background: var(--background);
  }
  .downloads-inner {
    width: min(100%, 772px);
    margin-inline: auto;
    padding: 44px clamp(20px, 5vw, 56px) 48px;
  }
  .title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-bottom: 24px;
  }
  h1 {
    margin: 0;
    font-size: 30px;
    font-weight: 620;
    letter-spacing: -0.03em;
    line-height: 1.2;
  }
  h1:focus { outline: none; }

  .group {
    margin: 0;
    padding: 0;
    list-style: none;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--card);
  }
  .row {
    display: grid;
    grid-template-columns: 20px minmax(0, 1fr) auto;
    align-items: center;
    gap: 12px;
    min-height: 56px;
    padding: 8px 16px;
  }
  .row + .row { border-top: 1px solid var(--border); }

  .details { display: grid; min-width: 0; }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 600;
  }
  .meta {
    display: flex;
    align-items: center;
    gap: 4px;
    flex-wrap: wrap;
    color: var(--muted-foreground);
    font-size: 13px;
  }
  .meta img { flex: none; }
  .row[data-state='failed'] .status { color: var(--destructive); }

  .indicator {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
  }
  .indicator svg {
    width: 18px;
    height: 18px;
    fill: none;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .row[data-state='done'] svg { stroke: var(--primary); }
  .row[data-state='failed'] svg {
    stroke: var(--destructive);
    border: 1.5px solid var(--destructive);
    border-radius: 50%;
  }
  .spinner {
    width: 16px;
    height: 16px;
    border: 2px solid var(--border);
    border-top-color: var(--primary);
    border-radius: 50%;
    animation: spin 0.9s linear infinite;
  }
  @keyframes spin { to { transform: rotate(360deg); } }
  @media (prefers-reduced-motion: reduce) {
    .spinner { animation-duration: 3s; }
  }

  .buttons { display: flex; gap: 6px; }
  .action {
    min-height: 30px;
    padding: 4px 10px;
    border: 1px solid #4b574f;
    border-radius: 8px;
    background: #2a322d;
    color: var(--foreground);
    font: inherit;
    font-size: 13px;
    white-space: nowrap;
    cursor: pointer;
  }
  .action:hover:not(:disabled) { background: #323c36; border-color: #66766b; }
  .action:disabled { opacity: 0.5; cursor: default; }

  p { margin: 8px 0 0; color: var(--muted-foreground); font-size: 13px; }
  .error { margin: 0 0 12px; color: var(--destructive); overflow-wrap: anywhere; }
  .empty { margin: 0; }

  @media (max-width: 650px) {
    .downloads-inner { padding-block: 24px; }
    .row { grid-template-columns: 20px minmax(0, 1fr); }
    .buttons { grid-column: 2; flex-wrap: wrap; }
  }

  @media (forced-colors: active) {
    .action { border-color: ButtonBorder; }
    .spinner { border-color: CanvasText; border-top-color: Highlight; }
  }
</style>
