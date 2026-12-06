<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { onMount } from 'svelte';
  import ContentArea, { type ContentBounds } from './components/ContentArea.svelte';

  const services = [
    { id: 'telegram', name: 'Telegram' },
    { id: 'discord', name: 'Discord' },
    { id: 'whatsapp', name: 'WhatsApp' },
    { id: 'classroom', name: 'Classroom' },
    { id: 'slack', name: 'Slack' },
    { id: 'teams', name: 'Microsoft Teams' },
  ] as const;
  type Service = (typeof services)[number];
  type ChatId = Exclude<Service['id'], 'classroom'>;
  type ActivationResult = { active: Service['id'] | null; error: string | null };
  type UnreadUpdate = { serviceId: ChatId; count: string | null };
  type AlertSettings = Partial<Record<ChatId, boolean>>;
  type TraySettings = { closeToTray: boolean; trayAvailable: boolean; preloadChats: ChatId[] };
  type StartupRegistration = { enabled: boolean | null; error: string | null };

  let content: { getBounds(): ContentBounds | undefined } | undefined = $state();
  let active = $state<Service['id'] | null>(null);
  let opening = $state<Service | null>(null);
  let error = $state('');
  let unread = $state<Partial<Record<ChatId, string | null>>>({});
  let alerts = $state<AlertSettings>({});
  let savingAlerts = $state(true);
  let alertError = $state('');
  let tray = $state<TraySettings>();
  let savingTray = $state(false);
  let trayError = $state('');
  let savingPreload = $state(false);
  let preloadError = $state('');
  let startup = $state<StartupRegistration>();
  let startupBusy = $state(false);
  // The Rust session can outlive a reload of the local shell during development.
  const requestKey = 'service-request-id';
  let latestRequest = Number(sessionStorage.getItem(requestKey) ?? 0);

  onMount(() => {
    let disposed = false;
    const cleanup: (() => void)[] = [];

    function track(unlisten: () => void) {
      if (disposed) unlisten();
      else cleanup.push(unlisten);
    }

    async function subscribe() {
      const shell = getCurrentWebview();
      track(await shell.listen<ChatId>('desktop-alert-open', ({ payload }) => {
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
    void invoke<AlertSettings>('desktop_alerts').then((settings) => {
      if (!disposed) alerts = settings;
    }).catch(() => {
      if (!disposed) alertError = 'Could not load desktop alert settings.';
    }).finally(() => {
      if (!disposed) savingAlerts = false;
    });
    void invoke<TraySettings>('tray_settings').then((settings) => {
      if (!disposed) tray = settings;
    }).catch(() => {
      if (!disposed) trayError = 'Could not load the window setting.';
    });
    return () => {
      disposed = true;
      cleanup.forEach((unlisten) => unlisten());
    };
  });

  async function setDesktopAlert(serviceId: ChatId, input: HTMLInputElement) {
    const enabled = input.checked;
    savingAlerts = true;
    alertError = '';
    try {
      await invoke('set_desktop_alert', { serviceId, enabled });
      alerts[serviceId] = enabled;
    } catch {
      input.checked = !!alerts[serviceId];
      alertError = 'Could not save your desktop alert setting.';
    } finally {
      savingAlerts = false;
    }
  }

  async function setCloseToTray(input: HTMLInputElement) {
    if (!tray) return;
    const enabled = input.checked;
    savingTray = true;
    trayError = '';
    try {
      await invoke('set_close_to_tray', { enabled });
      tray.closeToTray = enabled;
    } catch {
      input.checked = tray.closeToTray;
      trayError = 'Could not save the window setting.';
    } finally {
      savingTray = false;
    }
  }

  async function syncStartupRegistration(input?: HTMLInputElement) {
    if (startupBusy) return;
    startupBusy = true;
    try {
      startup = input
        ? await invoke<StartupRegistration>('set_startup_registration', { enabled: input.checked })
        : await invoke<StartupRegistration>('startup_registration');
    } catch {
      const actual = input
        ? await invoke<StartupRegistration>('startup_registration').catch(() => null)
        : null;
      startup = {
        enabled: actual?.enabled ?? null,
        error: input
          ? 'Could not change startup registration. Check Windows Settings > Apps > Startup, then retry.'
          : 'Could not read startup registration. Reopen Settings to retry.',
      };
    } finally {
      if (input) input.checked = startup?.enabled === true;
      startupBusy = false;
    }
  }

  async function setPreloadChat(serviceId: ChatId, input: HTMLInputElement) {
    if (!tray || savingPreload) return;
    const enabled = input.checked;
    savingPreload = true;
    preloadError = '';
    try {
      await invoke('set_preload_chat', { serviceId, enabled });
      tray.preloadChats = enabled
        ? [...tray.preloadChats, serviceId]
        : tray.preloadChats.filter((id) => id !== serviceId);
    } catch {
      input.checked = tray.preloadChats.includes(serviceId);
      preloadError = 'Could not save the startup chat setting.';
    } finally {
      savingPreload = false;
    }
  }

  async function activate(service: Service) {
    const bounds = content?.getBounds();
    if (!bounds) {
      error = `The content area is unavailable. Click ${service.name} to retry.`;
      return;
    }

    const requestId = ++latestRequest;
    sessionStorage.setItem(requestKey, String(requestId));
    opening = service;
    error = '';
    try {
      const result = await invoke<ActivationResult>('activate_service', {
        serviceId: service.id,
        requestId,
        bounds,
      });
      if (requestId === latestRequest) {
        active = result.active;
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

</script>

<div class="shell">
  <nav aria-label="Services">
    {#each services as service (service.id)}
      {@const badge = service.id === 'classroom' || service.id === 'slack' ? null : unread[service.id]}
      <button
        type="button"
        onclick={() => activate(service)}
        aria-current={active === service.id ? 'true' : undefined}
        aria-busy={opening?.id === service.id}
        aria-label={badge ? `${service.name}, ${badge} unread` : undefined}
        class:active={active === service.id}
      >
        <span class="service-name" class:wrap={service.id === 'teams'}>{service.name}</span>
        {#if badge}
          <span class="badge" aria-hidden="true">{badge}</span>
        {/if}
      </button>
    {/each}
    {#if error}
      <p class="error" role="alert">{error}</p>
    {/if}
    <details class="settings" ontoggle={(event) => {
      if (event.currentTarget.open) void syncStartupRegistration();
    }}>
      <summary>Settings</summary>
      <label>
        <input type="checkbox" role="switch"
          checked={tray?.trayAvailable && tray.closeToTray}
          disabled={!tray?.trayAvailable || savingTray}
          onchange={(event) => setCloseToTray(event.currentTarget)} />
        Close to system tray
      </label>
      {#if trayError}
        <p class="error" role="alert">{trayError}</p>
      {:else if tray && !tray.trayAvailable}
        <p>System tray unavailable</p>
      {/if}
      <label>
        <input type="checkbox" role="switch"
          checked={startup?.enabled === true}
          disabled={startupBusy || startup?.enabled == null}
          onchange={(event) => syncStartupRegistration(event.currentTarget)} />
        Start in the tray when I sign in to Windows
      </label>
      {#if startup?.error}
        <p class="error" role="alert">{startup.error}</p>
      {/if}
      <fieldset>
        <legend>Preload at sign-in</legend>
        {#each services as service (service.id)}
          {#if service.id !== 'classroom'}
            {@const id = service.id}
            <label>
              <input type="checkbox" checked={tray?.preloadChats.includes(id) ?? false}
                disabled={!tray || savingPreload}
                onchange={(event) => setPreloadChat(id, event.currentTarget)} />
              {service.name}
            </label>
          {/if}
        {/each}
        {#if preloadError}
          <p class="error" role="alert">{preloadError}</p>
        {/if}
      </fieldset>
      <fieldset>
        <legend>Desktop alerts</legend>
        {#each services as service (service.id)}
          {#if service.id !== 'classroom'}
            {@const id = service.id}
            <label>
              <input type="checkbox" checked={!!alerts[id]} disabled={savingAlerts}
                onchange={(event) => setDesktopAlert(id, event.currentTarget)} />
              {service.name}
            </label>
          {/if}
        {/each}
        {#if alertError}
          <p class="error" role="alert">{alertError}</p>
        {/if}
      </fieldset>
    </details>
  </nav>

  <ContentArea bind:this={content}>
    {#if !active}
      <p role="status">{opening ? `Opening ${opening.name}…` : 'Choose a messaging service to get started.'}</p>
    {/if}
  </ContentArea>
</div>

<style>
  :global(body) {
    margin: 0;
    overflow: hidden;
    background: #edf1f4;
    color: #435563;
    font-family: 'Segoe UI Variable', 'Segoe UI', system-ui, sans-serif;
  }

  .shell {
    display: grid;
    grid-template-columns: 132px minmax(0, 1fr);
    height: 100vh;
  }

  nav {
    box-sizing: border-box;
    padding: 14px 10px;
    overflow: auto;
    background: #202d3a;
    border-right: 1px solid #182430;
  }

  button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 4px;
    width: 100%;
    padding: 10px 7px 10px 8px;
    border: 1px solid #53718b;
    border-radius: 7px;
    background: #30465c;
    color: #f5faff;
    font: inherit;
    font-size: 0.875rem;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }

  .service-name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .badge {
    flex: none;
    min-width: 1.2em;
    padding: 1px 4px;
    border-radius: 999px;
    background: #d9ecfa;
    color: #203447;
    font-size: 0.71rem;
    font-variant-numeric: tabular-nums;
    line-height: 1.35;
    text-align: center;
  }

  .service-name.wrap { white-space: normal; }

  button + button {
    margin-top: 8px;
  }

  button:hover {
    background: #384f65;
  }

  button.active {
    background: #3c5f7e;
    border-color: #78a9cd;
  }

  button:focus-visible {
    outline: 2px solid #c1e7ff;
    outline-offset: 3px;
  }

  button[aria-busy='true'] {
    cursor: progress;
  }

  .error {
    margin: 12px 2px 0;
    color: #ffd4c3;
    font-size: 0.75rem;
    line-height: 1.45;
    overflow-wrap: anywhere;
  }

  .settings {
    margin: 14px 0 0;
    padding: 9px 7px;
    border-top: 1px solid #53718b;
    color: #e4eff7;
    font-size: 0.75rem;
  }

  summary { cursor: pointer; font-weight: 600; }
  .settings fieldset { border: 0; padding: 0; margin: 12px 0 0; }
  .settings legend { padding: 0; font-weight: 600; }
  .settings label {
    display: flex;
    gap: 5px;
    margin-top: 8px;
    align-items: center;
  }
  .settings input { margin: 0; accent-color: #78a9cd; }
</style>
