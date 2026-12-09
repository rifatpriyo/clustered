<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  import { serviceIcon, type ConfigurableServiceId, type Service } from '$lib/shell';
  import ThemePicker from './ThemePicker.svelte';

  type AlertSettings = Partial<Record<ConfigurableServiceId, boolean>>;
  type TraySettings = { closeToTray: boolean; trayAvailable: boolean; preloadChats: ConfigurableServiceId[] };
  type StartupRegistration = { enabled: boolean | null; error: string | null };

  let { open, services }: { open: boolean; services: Service[] } = $props();
  let heading: HTMLHeadingElement | undefined = $state();
  let alerts = $state<AlertSettings>({});
  let loadingAlerts = $state(true);
  let savingAlerts = $state(false);
  let alertError = $state('');
  let tray = $state<TraySettings>();
  let savingTray = $state(false);
  let trayError = $state('');
  let savingPreload = $state(false);
  let preloadError = $state('');
  let startup = $state<StartupRegistration>();
  let startupBusy = $state(false);

  onMount(() => {
    void invoke<AlertSettings>('desktop_alerts').then((settings) => {
      alerts = settings;
    }).catch(() => {
      alertError = 'Could not load desktop alert settings.';
    }).finally(() => {
      loadingAlerts = false;
    });
    void invoke<TraySettings>('tray_settings').then((settings) => {
      tray = settings;
    }).catch(() => {
      trayError = 'Could not load the window setting.';
    });
  });

  $effect(() => {
    if (open) untrack(() => void syncStartupRegistration());
  });

  $effect(() => {
    heading?.focus({ preventScroll: true });
  });

  async function setDesktopAlert(serviceId: ConfigurableServiceId, input: HTMLInputElement) {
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

  async function setPreloadChat(serviceId: ConfigurableServiceId, input: HTMLInputElement) {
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
      preloadError = 'Could not save the load at sign-in setting.';
    } finally {
      savingPreload = false;
    }
  }
</script>

{#if open}
  <div class="settings">
    <div class="settings-inner">
      <h1 tabindex="-1" bind:this={heading}>Settings</h1>

      <section aria-labelledby="appearance-settings">
        <h2 id="appearance-settings">Appearance</h2>
        <ThemePicker labelledby="appearance-settings" />
      </section>

      <section aria-labelledby="windows-settings">
        <h2 id="windows-settings">Windows startup and tray</h2>
        <div class="group">
          <label class="global-row">
            <span>Close to system tray</span>
            <input type="checkbox" role="switch"
              checked={tray?.trayAvailable && tray.closeToTray}
              disabled={!tray?.trayAvailable}
              aria-disabled={savingTray || undefined}
              onclick={(event) => { if (savingTray) event.preventDefault(); }}
              onchange={(event) => setCloseToTray(event.currentTarget)} />
          </label>
          <label class="global-row">
            <span>Start in the tray when I sign in to Windows</span>
            <input type="checkbox" role="switch"
              checked={startup?.enabled === true}
              disabled={startup?.enabled == null}
              aria-disabled={startupBusy || undefined}
              onclick={(event) => { if (startupBusy) event.preventDefault(); }}
              onchange={(event) => syncStartupRegistration(event.currentTarget)} />
          </label>
        </div>
        {#if trayError}
          <p class="error" role="alert">{trayError}</p>
        {:else if tray && !tray.trayAvailable}
          <p>System tray unavailable</p>
        {/if}
        {#if startup?.error}
          <p class="error" role="alert">{startup.error}</p>
        {/if}
      </section>

      <section aria-labelledby="service-settings">
        <h2 id="service-settings">Services</h2>
        <div class="group">
          <div class="service-row columns" aria-hidden="true">
            <span>Service</span>
            <span>Load at sign-in</span>
            <span>Desktop alerts</span>
          </div>
          {#each services as service (service.id)}
            {#if service.supportsPreferences}
              {@const id = service.id}
              <div class="service-row">
                <span class="service-name">
                  <img src={serviceIcon(id)} alt="" width="20" height="20" />
                  {service.name}
                </span>
                <label class="service-option">
                  <span aria-hidden="true">Load at sign-in</span>
                  <input type="checkbox" role="switch" aria-label={`${service.name}, Load at sign-in`}
                    checked={tray?.preloadChats.includes(id) ?? false}
                    disabled={!tray}
                    aria-disabled={savingPreload || undefined}
                    onclick={(event) => { if (savingPreload) event.preventDefault(); }}
                    onchange={(event) => setPreloadChat(id, event.currentTarget)} />
                </label>
                <label class="service-option">
                  <span aria-hidden="true">Desktop alerts</span>
                  <input type="checkbox" role="switch" aria-label={`${service.name}, Desktop alerts`}
                    checked={!!alerts[id]} disabled={loadingAlerts}
                    aria-disabled={savingAlerts || undefined}
                    onclick={(event) => { if (savingAlerts) event.preventDefault(); }}
                    onchange={(event) => setDesktopAlert(id, event.currentTarget)} />
                </label>
              </div>
            {/if}
          {/each}
        </div>
        {#if preloadError}
          <p class="error" role="alert">{preloadError}</p>
        {/if}
        {#if alertError}
          <p class="error" role="alert">{alertError}</p>
        {/if}
        <p>Selected services load when Messaging starts at Windows sign-in.</p>
      </section>
    </div>
  </div>
{/if}

<style>
  .settings {
    position: absolute;
    inset: 0;
    overflow: auto;
    scrollbar-width: thin;
    background: var(--background);
  }
  .settings-inner {
    width: min(100%, 772px);
    margin-inline: auto;
    padding: 44px clamp(20px, 5vw, 56px) 48px;
  }
  h1 {
    margin: 0 0 24px;
    font-size: 30px;
    font-weight: 620;
    letter-spacing: -0.03em;
    line-height: 1.2;
  }
  h1:focus { outline: none; }
  h2 {
    margin: 0 0 8px;
    font-size: 16px;
    font-weight: 600;
    line-height: 1.35;
  }
  section + section { margin-top: 24px; }

  .group {
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--card);
  }
  .global-row, .service-row {
    min-height: 44px;
    padding: 8px 16px;
  }
  .global-row, .service-option {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }
  .global-row + .global-row, .service-row + .service-row {
    border-top: 1px solid var(--border);
  }
  .service-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) repeat(2, 128px);
    align-items: center;
    gap: 8px;
  }
  .columns {
    min-height: 40px;
    border-radius: calc(var(--radius) - 1px) calc(var(--radius) - 1px) 0 0;
    background: #272e29;
    color: var(--muted-foreground);
    font-size: 13px;
  }
  .columns span:not(:first-child) { text-align: center; }
  .service-name {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .service-name img { flex: none; }
  .service-option { justify-content: center; }
  .service-option span { display: none; }

  input {
    appearance: none;
    position: relative;
    flex: none;
    width: 34px;
    height: 20px;
    margin: 0;
    border: 1px solid #819087;
    border-radius: 10px;
    background: #38423b;
    cursor: pointer;
  }
  input::after {
    content: '';
    position: absolute;
    top: 3px;
    left: 3px;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #d3dbd5;
  }
  input:checked {
    border-color: var(--primary);
    background: var(--primary);
  }
  input:checked::after {
    background: #19362a;
    transform: translateX(14px);
  }
  input:disabled { opacity: 0.55; cursor: default; }
  input[aria-disabled='true'] { cursor: wait; }
  input:hover:not(:disabled) { filter: brightness(1.12); }
  p { margin: 8px 0 0; color: var(--muted-foreground); font-size: 13px; }
  .error { color: var(--destructive); }

  @media (max-width: 650px) {
    .settings-inner { padding-block: 24px; }
    .columns { display: none; }
    .columns + .service-row { border-top: 0; }
    .service-row { grid-template-columns: minmax(0, 1fr); padding-block: 12px; }
    .service-name { font-weight: 600; }
    .service-option { justify-content: space-between; padding-inline-start: 28px; }
    .service-option span { display: inline; color: var(--muted-foreground); }
  }

  @media (forced-colors: active) {
    input { appearance: auto; }
    input::after { display: none; }
  }
</style>
