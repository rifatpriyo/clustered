<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { onMount, tick } from 'svelte';
  import ContentArea from './components/ContentArea.svelte';
  import Downloads from './components/Downloads.svelte';
  import ServiceRail from './components/ServiceRail.svelte';
  import Settings from './components/Settings.svelte';
  import type { Download, Overlay, Selection, Service, ServiceId } from './shell';

  type ShellState = { selection: Selection; services: Service[] };
  type UnreadUpdate = { serviceId: ServiceId; count: string | null };

  let content: ContentArea | undefined = $state();
  let rail: ServiceRail | undefined = $state();
  let services = $state<Service[]>([]);
  let selection = $state<Selection>({ active: null, settingsOpen: false, downloadsOpen: false, error: null });
  let pendingOverlay = $state<{ overlay: Overlay; open: boolean } | null>(null);
  let opening = $state<Service | null>(null);
  let error = $state('');
  let unread = $state<Partial<Record<ServiceId, string | null>>>({});
  let downloads = $state<Download[]>([]);
  let activeDownloads = $derived(downloads.filter((item) => item.state === 'saving').length);
  let toast = $state<Download | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | undefined;

  function overlayOpen(overlay: Overlay) {
    if (pendingOverlay) return pendingOverlay.open && pendingOverlay.overlay === overlay;
    return overlay === 'settings' ? selection.settingsOpen : selection.downloadsOpen;
  }

  function updateDownloads(next: Download[]) {
    const previous = new Map(downloads.map((item) => [item.id, item.state]));
    downloads = next;
    // Newest first, so the first transition is the most recent finish.
    const done = next.find((item) => item.state !== 'saving' && previous.get(item.id) === 'saving');
    if (done) showToast(done);
  }

  function showToast(item: Download) {
    clearTimeout(toastTimer);
    toast = item;
    toastTimer = setTimeout(() => { toast = null; }, 8000);
  }

  function dismissToast() {
    clearTimeout(toastTimer);
    toast = null;
  }

  async function openToast(item: Download) {
    dismissToast();
    if (item.state === 'failed') {
      if (!overlayOpen('downloads')) void showOverlay('downloads', true);
      return;
    }
    try {
      await invoke('open_download', { id: item.id });
    } catch (cause) {
      error = String(cause);
    }
  }

  // The native session outlives a reload of the local shell during development.
  const requestKey = 'service-request-id';
  let latestRequest = Number(sessionStorage.getItem(requestKey) ?? 0);

  function nextRequest() {
    const request = ++latestRequest;
    sessionStorage.setItem(requestKey, String(request));
    return request;
  }

  onMount(() => {
    let disposed = false;
    const cleanup: (() => void)[] = [];

    function track(unlisten: () => void) {
      if (disposed) unlisten();
      else cleanup.push(unlisten);
    }

    const ready = invoke<ShellState>('shell_state').then((state) => {
      if (disposed) return;
      services = state.services;
      selection = state.selection;
    }).catch(() => {
      if (!disposed) error = 'Could not load messaging services. Reopen Messaging to retry.';
    });

    async function subscribe() {
      const shell = getCurrentWebview();
      track(await shell.listen<ServiceId>('desktop-alert-open', async ({ payload }) => {
        await ready;
        const service = services.find((item) => item.id === payload);
        if (!disposed && service) void activate(service);
      }));
      track(await shell.listen<UnreadUpdate>('unread-count', ({ payload }) => {
        if (!disposed) unread[payload.serviceId] = payload.count;
      }));
      track(await shell.listen<Download[]>('downloads-changed', ({ payload }) => {
        if (!disposed) updateDownloads(payload);
      }));
      if (!disposed) downloads = await invoke<Download[]>('list_downloads');
      if (!disposed) await invoke('sync_unread');
    }

    void subscribe().catch(() => {
      if (!disposed) console.error('Could not subscribe to desktop updates.');
    });

    return () => {
      disposed = true;
      clearTimeout(toastTimer);
      cleanup.forEach((unlisten) => unlisten());
    };
  });

  async function activate(service: Service) {
    const bounds = content?.getBounds();
    if (!bounds) {
      error = `The content area is unavailable. Click ${service.name} to retry.`;
      return;
    }

    const requestId = nextRequest();
    pendingOverlay = null;
    opening = service;
    error = '';
    try {
      const result = await invoke<Selection>('activate_service', {
        serviceId: service.id,
        requestId,
        bounds,
      });
      if (requestId === latestRequest) {
        selection = result;
        if (result.error) error = `${result.error} Click ${service.name} to retry.`;
      }
    } catch (cause) {
      if (requestId === latestRequest) {
        error = `${cause instanceof Error ? cause.message : String(cause)} Click ${service.name} to retry.`;
      }
    } finally {
      if (requestId === latestRequest) opening = null;
    }
  }

  async function showOverlay(overlay: Overlay, open: boolean) {
    const name = overlay === 'settings' ? 'Settings' : 'Downloads';
    const bounds = content?.getBounds();
    if (!bounds) {
      error = `The content area is unavailable. Click ${name} to retry.`;
      return;
    }

    const requestId = nextRequest();
    opening = null;
    pendingOverlay = { overlay, open };
    error = '';
    const command = overlay === 'settings' ? 'set_settings_open' : 'set_downloads_open';
    try {
      const result = await invoke<Selection>(command, { open, requestId, bounds });
      if (requestId !== latestRequest) return;
      selection = result;
      error = result.error ?? '';
      if (!result.settingsOpen && !result.downloadsOpen && !result.active) {
        await tick();
        if (requestId === latestRequest) {
          if (overlay === 'settings') rail?.focusSettings();
          else rail?.focusDownloads();
        }
      }
    } catch (cause) {
      if (requestId === latestRequest) error = String(cause);
    } finally {
      if (requestId === latestRequest) pendingOverlay = null;
    }
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key !== 'Escape') return;
    const open = (['settings', 'downloads'] as const).find(overlayOpen);
    if (open) {
      event.preventDefault();
      void showOverlay(open, false);
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="shell">
  <ServiceRail
    bind:this={rail}
    {services}
    active={selection.active}
    opening={opening?.id ?? null}
    {unread}
    settingsOpen={selection.settingsOpen}
    downloadsOpen={selection.downloadsOpen}
    {activeDownloads}
    select={activate}
    toggleSettings={() => showOverlay('settings', !overlayOpen('settings'))}
    toggleDownloads={() => showOverlay('downloads', !overlayOpen('downloads'))}
  />
  <div class="workspace">
    <div class="notices">
      {#if error}
        <p class="error" role="alert">{error}</p>
      {/if}
      {#if toast}
        {@const item = toast}
        <div class="toast" role="status" data-state={item.state}>
          <button type="button" class="toast-main" onclick={() => openToast(item)}>
            {#if item.state === 'failed'}
              <span>Download failed: <strong>{item.fileName}</strong></span>
              <span class="toast-action">Show downloads</span>
            {:else}
              <span>Downloaded <strong>{item.fileName}</strong></span>
              <span class="toast-action">{item.opensInFolder ? 'Show in folder' : 'Open'}</span>
            {/if}
          </button>
          <button type="button" class="toast-close" aria-label="Dismiss" onclick={dismissToast}>×</button>
        </div>
      {/if}
    </div>
    <ContentArea bind:this={content}>
      <Settings open={selection.settingsOpen} {services} />
      <Downloads open={selection.downloadsOpen} {downloads} {services} />
      {#if !selection.settingsOpen && !selection.downloadsOpen && !selection.active}
        <p class="empty" role="status">{opening ? `Opening ${opening.name}…` : 'Choose a messaging service to get started.'}</p>
      {/if}
    </ContentArea>
  </div>
</div>

<style>
  :global(:root) {
    color-scheme: dark;
    --chrome: #171b1a;
    --settings-bg: #181d1a;
    --surface: #202622;
    --separator: #384039;
    --text: #f0f3f0;
    --muted: #b8c4bc;
    --accent: #88dfbc;
    --error: #ffd0bd;
    --rail-width: 64px;
    --tile-size: 44px;
    --control-radius: 10px;
  }
  :global(*, *::before, *::after) { box-sizing: border-box; }
  :global(body) {
    margin: 0;
    overflow: hidden;
    background: var(--settings-bg);
    color: var(--text);
    font: 14px/1.45 'Segoe UI', system-ui, sans-serif;
  }
  :global(button:focus-visible, input:focus-visible) {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  .shell {
    display: grid;
    grid-template-columns: var(--rail-width) minmax(0, 1fr);
    height: 100vh;
  }
  .workspace {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    min-width: 0;
    min-height: 0;
  }
  .workspace :global(main) { grid-row: 2; }
  .notices { grid-row: 1; min-width: 0; }
  .empty { margin: 24px; text-align: center; color: var(--muted); }
  .error {
    margin: 0;
    padding: 8px 16px;
    background: var(--surface);
    border-bottom: 1px solid var(--separator);
    color: var(--error);
    overflow-wrap: anywhere;
  }
  .toast {
    display: flex;
    align-items: stretch;
    background: #26362f;
    border-bottom: 1px solid #45594e;
  }
  .toast[data-state='failed'] { background: var(--surface); border-color: var(--separator); }
  .toast button {
    border: 0;
    background: transparent;
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .toast-main {
    display: flex;
    flex: 1;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-width: 0;
    padding: 8px 16px;
    text-align: start;
  }
  .toast-main > span:first-child {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .toast[data-state='failed'] .toast-main > span:first-child { color: var(--error); }
  .toast-action { flex: none; color: var(--accent); font-weight: 600; }
  .toast-close { width: 40px; color: var(--muted); font-size: 18px; }
  .toast button:hover { background: rgb(255 255 255 / 0.05); }
  .toast button:focus-visible { outline-offset: -2px; }
</style>
