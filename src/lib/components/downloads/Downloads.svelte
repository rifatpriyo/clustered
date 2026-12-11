<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { tick } from 'svelte';
  import CircleAlertIcon from '@lucide/svelte/icons/circle-alert';
  import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
  import DownloadIcon from '@lucide/svelte/icons/download';
  import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
  import FolderOpenIcon from '@lucide/svelte/icons/folder-open';
  import ShieldIcon from '@lucide/svelte/icons/shield';
  import TrashIcon from '@lucide/svelte/icons/trash-2';
  import XIcon from '@lucide/svelte/icons/x';
  import * as Alert from '$lib/components/ui/alert';
  import { Badge } from '$lib/components/ui/badge';
  import { Button } from '$lib/components/ui/button';
  import * as DropdownMenu from '$lib/components/ui/dropdown-menu';
  import * as Empty from '$lib/components/ui/empty';
  import * as Item from '$lib/components/ui/item';
  import ProgressRing from '$lib/components/brand/ProgressRing.svelte';
  import { serviceIcon, type Download, type Service } from '$lib/shell';
  import { fileIcon, fullTime, groupByDay, relativeTime } from './downloadInfo';
  import FileName from './FileName.svelte';

  let { open, downloads, services }: { open: boolean; downloads: Download[]; services: Service[] } = $props();
  let heading: HTMLHeadingElement | undefined = $state();
  let error = $state('');
  let now = $state(Date.now());

  let finished = $derived(downloads.some((item) => item.state !== 'saving'));
  let groups = $derived(groupByDay(downloads, now));
  let countLabel = $derived(`${downloads.length} ${downloads.length === 1 ? 'file' : 'files'}`);

  $effect(() => {
    heading?.focus({ preventScroll: true });
  });

  // Keep relative times fresh while the pane is open.
  $effect(() => {
    if (!open) {
      error = '';
      return;
    }
    now = Date.now();
    const timer = setInterval(() => (now = Date.now()), 30_000);
    return () => clearInterval(timer);
  });

  function serviceName(item: Download) {
    return services.find((service) => service.id === item.serviceId)?.name ?? item.serviceId;
  }

  async function run(command: string, args: Record<string, unknown> = {}) {
    error = '';
    try {
      await invoke(command, args);
      // Removing rows takes away the focused control, so return focus to the pane.
      if (command === 'remove_download' || command === 'clear_finished_downloads') {
        await tick();
        const focused = document.activeElement;
        if (!focused || focused === document.body || focused.matches(':disabled')) heading?.focus();
      }
    } catch (cause) {
      error = String(cause);
    }
  }
</script>

{#if open}
  <div class="pane">
    <div class="pane-inner">
      <div class="title">
        <div>
          <h1 tabindex="-1" bind:this={heading}>Downloads</h1>
          {#if downloads.length}
            <p class="count">{countLabel}</p>
          {/if}
        </div>
        <Button variant="secondary" disabled={!finished} onclick={() => run('clear_finished_downloads')}>
          Clear finished
        </Button>
      </div>

      {#if error}
        <Alert.Root variant="destructive" class="mb-4 pr-12">
          <CircleAlertIcon aria-hidden="true" />
          <Alert.Description class="text-foreground">{error}</Alert.Description>
          <Alert.Action class="top-1.5 right-1.5">
            <Button variant="ghost" size="icon-sm" aria-label="Dismiss" onclick={() => (error = '')}>
              <XIcon aria-hidden="true" />
            </Button>
          </Alert.Action>
        </Alert.Root>
      {/if}

      {#if downloads.length}
        {#each groups as group (group.label)}
          <section aria-labelledby={`downloads-${group.label}`}>
            <h2 id={`downloads-${group.label}`}>{group.label}</h2>
            <ul class="group">
              {#each group.items as item (item.id)}
                {@const Icon = fileIcon(item.fileName)}
                {@const time = item.finishedAt ?? item.startedAt}
                <li>
                  <Item.Root class="row" data-state={item.state}>
                    <Item.Media class="file-icon">
                      <Icon size={20} strokeWidth={1.75} aria-hidden="true" />
                    </Item.Media>
                    <Item.Content class="min-w-0">
                      <Item.Title class="w-full">
                        <FileName class="name" name={item.fileName} title={item.path} />
                      </Item.Title>
                      <Item.Description class="meta">
                        <img src={serviceIcon(item.serviceId)} alt="" width="14" height="14" />
                        <span>{serviceName(item)}</span>
                        <span aria-hidden="true">·</span>
                        {#if item.state === 'saving'}
                          <span class="status"><ProgressRing size={14} /> Downloading…</span>
                        {:else if item.state === 'done'}
                          <span class="status" title={fullTime(time)}>
                            <CircleCheckIcon size={14} class="text-primary" aria-hidden="true" />
                            {relativeTime(time, now)}
                          </span>
                        {:else}
                          <span class="status failed"><CircleAlertIcon size={14} aria-hidden="true" /> Failed</span>
                        {/if}
                        {#if item.opensInFolder}
                          <Badge variant="secondary" class="program">
                            <ShieldIcon aria-hidden="true" /> Program · opens in folder
                          </Badge>
                        {/if}
                      </Item.Description>
                    </Item.Content>
                    <Item.Actions class="actions">
                      {#if item.state !== 'failed'}
                        {#if item.opensInFolder}
                          <Button size="sm" disabled={item.state !== 'done'}
                            aria-label={`Show ${item.fileName} in folder`}
                            onclick={() => run('reveal_download', { id: item.id })}>Show in folder</Button>
                        {:else}
                          <Button size="sm" disabled={item.state !== 'done'}
                            aria-label={`Open ${item.fileName}`}
                            onclick={() => run('open_download', { id: item.id })}>Open</Button>
                        {/if}
                      {/if}
                      <DropdownMenu.Root>
                        <DropdownMenu.Trigger>
                          {#snippet child({ props })}
                            <Button {...props} variant="ghost" size="icon-sm" aria-label={`More actions for ${item.fileName}`}>
                              <EllipsisIcon aria-hidden="true" />
                            </Button>
                          {/snippet}
                        </DropdownMenu.Trigger>
                        <DropdownMenu.Content align="end" class="w-auto min-w-48">
                          {#if !item.opensInFolder}
                            <DropdownMenu.Item disabled={item.state !== 'done'} onSelect={() => run('reveal_download', { id: item.id })}>
                              <FolderOpenIcon aria-hidden="true" /> Show in folder
                            </DropdownMenu.Item>
                          {/if}
                          <DropdownMenu.Item disabled={item.state === 'saving'} onSelect={() => run('remove_download', { id: item.id })}>
                            <TrashIcon aria-hidden="true" />
                            <span class="menu-text">Remove from list<small>The file stays on disk</small></span>
                          </DropdownMenu.Item>
                        </DropdownMenu.Content>
                      </DropdownMenu.Root>
                    </Item.Actions>
                  </Item.Root>
                </li>
              {/each}
            </ul>
          </section>
        {/each}
      {:else}
        <Empty.Root class="empty">
          <Empty.Header>
            <Empty.Media variant="icon">
              <DownloadIcon strokeWidth={1.75} aria-hidden="true" />
            </Empty.Media>
            <Empty.Title>No downloads yet</Empty.Title>
            <Empty.Description class="empty-help">
              Files you download from your services appear here and are saved to your Downloads folder.
            </Empty.Description>
          </Empty.Header>
        </Empty.Root>
      {/if}
    </div>
  </div>
{/if}

<style>
  .pane {
    position: absolute;
    inset: 0;
    overflow: auto;
    scrollbar-width: thin;
    /* Space for the scrollbar is kept, so rows never jump sideways when it appears. */
    scrollbar-gutter: stable;
    background: var(--background);
    container-type: inline-size;
  }
  .pane-inner {
    width: min(100%, var(--pane-width));
    margin-inline: auto;
    padding: 40px clamp(20px, 5vw, 48px) 48px;
  }
  .title {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px;
    margin-bottom: 24px;
  }
  h1 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-title);
    font-weight: 600;
    letter-spacing: -0.02em;
    line-height: 1.2;
    text-wrap: balance;
  }
  h1:focus { outline: none; }
  .count { margin: 2px 0 0; color: var(--muted-foreground); font-size: var(--text-secondary); }

  section + section { margin-top: 24px; }
  /* Sentence case, like every other label in Oriole. */
  h2 {
    margin: 0 0 8px;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
    font-weight: 600;
    line-height: 1.2;
    text-wrap: balance;
  }
  .group {
    margin: 0;
    padding: 0;
    list-style: none;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--card);
  }
  li + li { border-top: 1px solid var(--border); }

  .group :global(.row) {
    flex-wrap: nowrap;
    gap: 12px;
    padding: 10px 12px 10px 16px;
    border-radius: 0;
  }
  .group :global(.file-icon) { color: var(--muted-foreground); }
  .group :global(.row[data-state='failed'] .file-icon) { color: var(--destructive); }
  .group :global(.name) {
    display: flex;
    font-size: var(--text-body);
    font-weight: 600;
  }
  .group :global(.meta) {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 6px;
    font-size: var(--text-caption);
  }
  .group :global(.meta img) { flex: none; width: 14px; height: 14px; }
  .status { display: inline-flex; align-items: center; gap: 4px; }
  .status.failed { color: var(--destructive); }
  .group :global(.program) { margin-inline-start: 2px; }
  .group :global(.actions) { flex: none; gap: 4px; }

  .menu-text { display: grid; }
  .menu-text small { color: var(--muted-foreground); font-size: var(--text-caption); }

  .pane-inner :global(.empty-help) {
    max-width: 65ch;
    text-wrap: pretty;
  }
  .pane-inner :global(.empty) {
    margin-top: 24px;
    border: 1px dashed var(--border);
    border-radius: var(--radius);
    background: var(--card);
  }

  /* Narrow windows: actions wrap under the text. */
  @container (max-width: 560px) {
    .pane-inner { padding-block: 24px; }
    .group :global(.row) { flex-wrap: wrap; }
    .group :global(.actions) { width: 100%; justify-content: flex-end; }
  }

  @media (forced-colors: active) {
    .group, .pane-inner :global(.empty) { border-color: CanvasText; }
  }
</style>
