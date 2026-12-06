<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { onMount, tick } from 'svelte';
  import ContentArea from './components/ContentArea.svelte';
  import ServiceRail from './components/ServiceRail.svelte';
  import Settings from './components/Settings.svelte';
  import type { Selection, Service, ServiceId } from './shell';

  type ShellState = { selection: Selection; services: Service[] };
  type UnreadUpdate = { serviceId: ServiceId; count: string | null };

  let content: ContentArea | undefined = $state();
  let rail: ServiceRail | undefined = $state();
  let services = $state<Service[]>([]);
  let selection = $state<Selection>({ active: null, settingsOpen: false, error: null });
  let pendingSettings = $state<boolean | null>(null);
  let opening = $state<Service | null>(null);
  let error = $state('');
  let unread = $state<Partial<Record<ServiceId, string | null>>>({});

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

  async function activate(service: Service) {
    const bounds = content?.getBounds();
    if (!bounds) {
      error = `The content area is unavailable. Click ${service.name} to retry.`;
      return;
    }

    const requestId = nextRequest();
    pendingSettings = null;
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

  async function showSettings(open: boolean) {
    const bounds = content?.getBounds();
    if (!bounds) {
      error = 'The content area is unavailable. Click Settings to retry.';
      return;
    }

    const requestId = nextRequest();
    opening = null;
    pendingSettings = open;
    error = '';
    try {
      const result = await invoke<Selection>('set_settings_open', { open, requestId, bounds });
      if (requestId !== latestRequest) return;
      selection = result;
      error = result.error ?? '';
      if (!result.settingsOpen && !result.active) {
        await tick();
        if (requestId === latestRequest) rail?.focusSettings();
      }
    } catch (cause) {
      if (requestId === latestRequest) error = String(cause);
    } finally {
      if (requestId === latestRequest) pendingSettings = null;
    }
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && (pendingSettings ?? selection.settingsOpen)) {
      event.preventDefault();
      void showSettings(false);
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
    select={activate}
    toggleSettings={() => showSettings(!(pendingSettings ?? selection.settingsOpen))}
  />
  <div class="workspace">
    {#if error}
      <p class="error" role="alert">{error}</p>
    {/if}
    <ContentArea bind:this={content}>
      <Settings open={selection.settingsOpen} {services} />
      {#if !selection.settingsOpen && !selection.active}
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
  .empty { margin: 24px; text-align: center; color: var(--muted); }
  .error {
    margin: 0;
    padding: 8px 16px;
    background: var(--surface);
    border-bottom: 1px solid var(--separator);
    color: var(--error);
    overflow-wrap: anywhere;
  }
</style>
