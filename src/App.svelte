<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { onMount, tick } from 'svelte';
  import ContentArea from '$lib/components/shell/ContentArea.svelte';
  import DownloadToast from '$lib/components/shell/DownloadToast.svelte';
  import ErrorNotice from '$lib/components/shell/ErrorNotice.svelte';
  import Downloads from '$lib/components/downloads/Downloads.svelte';
  import ServiceRail from '$lib/components/shell/ServiceRail.svelte';
  import TitleBar from '$lib/components/shell/TitleBar.svelte';
  import Welcome from '$lib/components/shell/Welcome.svelte';
  import Settings from '$lib/components/settings/Settings.svelte';
  import type { Download, Overlay, Selection, Service, ServiceId } from '$lib/shell';
  import { railPosition } from '$lib/rail.svelte';
  import { theme } from '$lib/theme.svelte';
  import { updates, type UpdateProgress } from '$lib/updates.svelte';

  type ShellState = { selection: Selection; services: Service[] };
  type UnreadUpdate = { serviceId: ServiceId; count: string | null };

  let content: ContentArea | undefined = $state();
  let rail: ServiceRail | undefined = $state();
  let services = $state<Service[]>([]);
  let selection = $state<Selection>({ active: null, settingsOpen: false, downloadsOpen: false, error: null });
  // What the title bar names after "oriole", as the Windows caption does.
  let titlePane = $derived(
    selection.settingsOpen ? 'Settings'
      : selection.downloadsOpen ? 'Downloads'
      : (services.find((service) => service.id === selection.active)?.name ?? null),
  );
  let pendingOverlay = $state<{ overlay: Overlay; open: boolean } | null>(null);
  let opening = $state<Service | null>(null);
  // The service whose icon is filling with colour. Set only for a first load, and
  // cleared once both the fill and the load are done.
  let filling = $state<ServiceId | null>(null);
  // An error shown above the page, with the action that failed so it can be retried.
  let error = $state<{ message: string; retry?: () => void } | null>(null);

  function fail(message: string, retry?: () => void) {
    error = { message, retry: retry && (() => { error = null; retry(); }) };
  }
  let unread = $state<Partial<Record<ServiceId, string | null>>>({});
  let downloads = $state<Download[]>([]);
  let activeDownloads = $derived(downloads.filter((item) => item.state === 'saving').length);
  let toast = $state<Download | null>(null);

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
    toast = item;
  }

  function dismissToast() {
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
      fail(String(cause), () => void openToast(item));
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
    const cleanup: (() => void)[] = [theme.start(), railPosition.start()];

    function track(unlisten: () => void) {
      if (disposed) unlisten();
      else cleanup.push(unlisten);
    }

    const ready = invoke<ShellState>('shell_state').then((state) => {
      if (disposed) return;
      services = state.services;
      selection = state.selection;
    }).catch(() => {
      // The native session survives a reload of the shell, so reloading is a safe retry.
      if (!disposed) fail('Could not load your services.', () => location.reload());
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
      track(await shell.listen<UpdateProgress>('update-progress', ({ payload }) => updates.downloaded(payload)));
      track(await shell.listen('update-installing', () => updates.installing()));
      track(await shell.listen('open-update-check', async () => {
        await ready;
        if (!disposed) void openUpdateCheck();
      }));
      if (!disposed) downloads = await invoke<Download[]>('list_downloads');
      if (!disposed) await invoke('sync_unread');
    }

    void subscribe().catch(() => {
      if (!disposed) console.error('Could not subscribe to desktop updates.');
    });

    return () => {
      disposed = true;
      cleanup.forEach((unlisten) => unlisten());
    };
  });

  // Moving the rail to the opposite side moves the content area without resizing
  // it, which no observer reports. The native page must still follow.
  $effect(() => {
    void railPosition.current;
    void tick().then(() => content?.report());
  });

  async function activate(service: Service) {
    const bounds = content?.getBounds();
    if (!bounds) {
      fail(`Could not open ${service.name}.`, () => void activate(service));
      return;
    }

    const requestId = nextRequest();
    pendingOverlay = null;
    opening = service;
    // A second click on the same service keeps its fill going.
    if (filling !== service.id) filling = null;
    error = null;
    // If this can't be answered, open the service without the fill.
    const loaded = await invoke<boolean>('is_service_loaded', { serviceId: service.id }).catch(() => true);
    if (requestId !== latestRequest) return;
    if (!loaded) filling = service.id;
    try {
      const result = await invoke<Selection>('activate_service', {
        serviceId: service.id,
        requestId,
        bounds,
      });
      if (requestId === latestRequest) {
        selection = result;
        if (result.error) {
          filling = null;
          fail(result.error, () => void activate(service));
        }
      }
    } catch (cause) {
      if (requestId === latestRequest) {
        filling = null;
        fail(cause instanceof Error ? cause.message : String(cause), () => void activate(service));
      }
    } finally {
      if (requestId === latestRequest) opening = null;
    }
  }

  async function showOverlay(overlay: Overlay, open: boolean) {
    const name = overlay === 'settings' ? 'Settings' : 'Downloads';
    const bounds = content?.getBounds();
    if (!bounds) {
      fail(`Could not ${open ? 'open' : 'close'} ${name}.`, () => void showOverlay(overlay, open));
      return;
    }

    const requestId = nextRequest();
    opening = null;
    filling = null;
    pendingOverlay = { overlay, open };
    error = null;
    const command = overlay === 'settings' ? 'set_settings_open' : 'set_downloads_open';
    try {
      const result = await invoke<Selection>(command, { open, requestId, bounds });
      if (requestId !== latestRequest) return;
      selection = result;
      if (result.error) fail(result.error, () => void showOverlay(overlay, open));
      if (!result.settingsOpen && !result.downloadsOpen && !result.active) {
        await tick();
        if (requestId === latestRequest) {
          if (overlay === 'settings') rail?.focusSettings();
          else rail?.focusDownloads();
        }
      }
    } catch (cause) {
      if (requestId === latestRequest) fail(String(cause), () => void showOverlay(overlay, open));
    } finally {
      if (requestId === latestRequest) pendingOverlay = null;
    }
  }

  // Check for updates in the tray menu.
  async function openUpdateCheck() {
    if (!overlayOpen('settings')) await showOverlay('settings', true);
    if (overlayOpen('settings')) void updates.check({ reveal: true });
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key !== 'Escape') return;
    // Esc inside a menu closes only the menu, not the pane behind it.
    const target = event.target instanceof Element ? event.target : null;
    if (event.defaultPrevented || target?.closest('[role="menu"], [data-slot="dropdown-menu-content"]')) return;
    const open = (['settings', 'downloads'] as const).find(overlayOpen);
    if (open) {
      event.preventDefault();
      void showOverlay(open, false);
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="window">
<TitleBar pane={titlePane} />
<div class="shell">
  <ServiceRail
    bind:this={rail}
    {services}
    active={selection.active}
    opening={opening?.id ?? null}
    {filling}
    {unread}
    settingsOpen={selection.settingsOpen}
    downloadsOpen={selection.downloadsOpen}
    {activeDownloads}
    select={activate}
    filled={(id) => { if (filling === id) filling = null; }}
    toggleSettings={() => showOverlay('settings', !overlayOpen('settings'))}
    toggleDownloads={() => showOverlay('downloads', !overlayOpen('downloads'))}
  />
  <div class="workspace">
    <div class="notices">
      {#if error}
        <ErrorNotice message={error.message} retry={error.retry} dismiss={() => (error = null)} />
      {/if}
      {#if toast}
        <DownloadToast item={toast} act={openToast} dismiss={dismissToast} />
      {/if}
    </div>
    <ContentArea bind:this={content}>
      <Settings open={selection.settingsOpen} {services} />
      <Downloads open={selection.downloadsOpen} {downloads} {services} />
      {#if !selection.settingsOpen && !selection.downloadsOpen && !selection.active}
        <Welcome {services} {opening} {filling} select={activate} />
      {/if}
    </ContentArea>
  </div>
</div>
</div>

<style>
  .window {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    height: 100vh;
  }
  .shell {
    display: grid;
    grid-template: 'rail main' minmax(0, 1fr) / var(--rail-width) minmax(0, 1fr);
    min-height: 0;
  }
  /* The rail stays first in the DOM on every side, so Tab order never changes. */
  :global(html[data-rail='right']) .shell {
    grid-template: 'main rail' minmax(0, 1fr) / minmax(0, 1fr) var(--rail-width);
  }
  :global(html[data-rail='top']) .shell {
    grid-template: 'rail' var(--rail-width) 'main' minmax(0, 1fr) / minmax(0, 1fr);
  }
  :global(html[data-rail='bottom']) .shell {
    grid-template: 'main' minmax(0, 1fr) 'rail' var(--rail-width) / minmax(0, 1fr);
  }
  .workspace {
    grid-area: main;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    min-width: 0;
    min-height: 0;
  }
  /* Notices sit above the content area and push the service page down.
     Their height is never animated, because each frame would resize the native webview. */
  .notices { grid-row: 1; min-width: 0; }
  .workspace :global(main) { grid-row: 2; }
</style>
