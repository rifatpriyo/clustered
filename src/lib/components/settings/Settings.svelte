<script lang="ts">
  import { getVersion } from '@tauri-apps/api/app';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  import { APP_NAME, TAGLINE } from '$lib/brand';
  import { Button } from '$lib/components/ui/button';
  import { Label } from '$lib/components/ui/label';
  import { Switch } from '$lib/components/ui/switch';
  import { SaveQueue } from '$lib/saveQueue';
  import { serviceIcon, type ConfigurableServiceId, type Service } from '$lib/shell';
  import OrioleMark from '$lib/components/brand/OrioleMark.svelte';
  import RailPositionPicker from './RailPositionPicker.svelte';
  import ThemePicker from './ThemePicker.svelte';
  import UpdateCheck from './UpdateCheck.svelte';

  type AlertSettings = Partial<Record<ConfigurableServiceId, boolean>>;
  type TraySettings = { closeToTray: boolean; trayAvailable: boolean; preloadChats: ConfigurableServiceId[]; taskbarDot: boolean };
  type StartupRegistration = { enabled: boolean | null; error: string | null };

  let { open, services }: { open: boolean; services: Service[] } = $props();
  let heading: HTMLHeadingElement | undefined = $state();
  let alerts = $state<AlertSettings>({});
  let loadingAlerts = $state(true);
  let alertError = $state('');
  let previews = $state<boolean>();
  let previewError = $state('');
  let tray = $state<TraySettings>();
  let trayError = $state('');
  let preloadError = $state('');
  // Settings stays mounted, so each group loads once; a failed load offers Try again.
  let alertLoadFailed = $state(false);
  let previewLoadFailed = $state(false);
  let trayLoadFailed = $state(false);
  let startup = $state<StartupRegistration>();
  let version = $state('');

  let configurable = $derived(
    services.filter((service): service is Extract<Service, { supportsPreferences: true }> => service.supportsPreferences),
  );
  let unconfigurable = $derived(services.filter((service) => !service.supportsPreferences).map((service) => service.name));

  onMount(() => {
    loadAlerts();
    loadPreviews();
    loadTray();
    void getVersion().then((value) => (version = value)).catch(() => {});
  });

  function loadAlerts() {
    alertLoadFailed = false;
    loadingAlerts = true;
    void invoke<AlertSettings>('desktop_alerts').then((settings) => {
      alerts = settings;
      loadingAlerts = false;
    }).catch(() => {
      alertLoadFailed = true;
    });
  }

  function loadPreviews() {
    previewLoadFailed = false;
    void invoke<boolean>('alert_previews').then((value) => {
      previews = value;
    }).catch(() => {
      previewLoadFailed = true;
    });
  }

  function loadTray() {
    trayLoadFailed = false;
    void invoke<TraySettings>('tray_settings').then((settings) => {
      tray = settings;
    }).catch(() => {
      trayLoadFailed = true;
    });
  }

  function openStartupSettings() {
    void invoke('open_startup_settings').catch(console.error);
  }

  $effect(() => {
    if (!open) return;
    untrack(() => {
      if (!startupQueue.busy) startupChangeFailed = false;
      void readStartupRegistration();
    });
  });

  $effect(() => {
    heading?.focus({ preventScroll: true });
  });

  // Switches change on the click, and every click counts. Each settings file
  // has one queue that saves in order; a failed save rolls back only its own
  // switch. See saveQueue.ts.
  const alertQueue = new SaveQueue<ConfigurableServiceId, boolean>({
    save: (serviceId, enabled) => invoke('set_desktop_alert', { serviceId, enabled }),
    rollback: (serviceId, saved) => {
      alerts[serviceId] = saved;
      alertError = 'Could not save your desktop alert setting.';
    },
  });

  const previewQueue = new SaveQueue<'previews', boolean>({
    save: (_, enabled) => invoke('set_alert_previews', { enabled }),
    rollback: (_, saved) => {
      previews = saved;
      previewError = 'Could not save the message preview setting.';
    },
  });

  type WindowKey = 'closeToTray' | 'taskbarDot' | `preload:${ConfigurableServiceId}`;
  const windowQueue = new SaveQueue<WindowKey, boolean>({
    save: (key, enabled) => {
      if (key === 'closeToTray') return invoke('set_close_to_tray', { enabled });
      if (key === 'taskbarDot') return invoke('set_taskbar_dot', { enabled });
      return invoke('set_preload_chat', { serviceId: key.slice('preload:'.length), enabled });
    },
    rollback: (key, saved) => {
      if (!tray) return;
      if (key === 'closeToTray') {
        tray.closeToTray = saved;
        trayError = 'Could not save the window setting.';
      } else if (key === 'taskbarDot') {
        tray.taskbarDot = saved;
        trayError = 'Could not save the unread dot setting.';
      } else {
        showPreload(key.slice('preload:'.length) as ConfigurableServiceId, saved);
        preloadError = 'Could not save the load at sign-in setting.';
      }
    },
  });

  // Rust answers a failed change with the registration as it really is, so
  // the switch reads it again once the last save is done.
  let startupChangeFailed = $state(false);
  const startupQueue = new SaveQueue<'startup', boolean>({
    save: async (_, enabled) => {
      const result = await invoke<StartupRegistration>('set_startup_registration', { enabled });
      if (result.error || result.enabled !== enabled) throw new Error(result.error ?? 'not changed');
    },
    rollback: () => {
      startupChangeFailed = true;
    },
    settled: () => void readStartupRegistration(),
  });

  function setDesktopAlert(serviceId: ConfigurableServiceId, enabled: boolean) {
    if (loadingAlerts) return;
    const shown = !!alerts[serviceId];
    alerts[serviceId] = enabled;
    alertError = '';
    void alertQueue.set(serviceId, enabled, shown);
  }

  function setPreviews(enabled: boolean) {
    if (previews === undefined) return;
    const shown = previews;
    previews = enabled;
    previewError = '';
    void previewQueue.set('previews', enabled, shown);
  }

  function setCloseToTray(enabled: boolean) {
    if (!tray) return;
    const shown = tray.closeToTray;
    tray.closeToTray = enabled;
    trayError = '';
    void windowQueue.set('closeToTray', enabled, shown);
  }

  function setTaskbarDot(enabled: boolean) {
    if (!tray) return;
    const shown = tray.taskbarDot;
    tray.taskbarDot = enabled;
    trayError = '';
    void windowQueue.set('taskbarDot', enabled, shown);
  }

  function showPreload(serviceId: ConfigurableServiceId, enabled: boolean) {
    if (!tray) return;
    const others = tray.preloadChats.filter((id) => id !== serviceId);
    tray.preloadChats = enabled ? [...others, serviceId] : others;
  }

  function setPreloadChat(serviceId: ConfigurableServiceId, enabled: boolean) {
    if (!tray) return;
    const shown = tray.preloadChats.includes(serviceId);
    showPreload(serviceId, enabled);
    preloadError = '';
    void windowQueue.set(`preload:${serviceId}`, enabled, shown);
  }

  function setStartupRegistration(enabled: boolean) {
    if (!startup || startup.enabled == null) return;
    const shown = startup.enabled;
    startup = { ...startup, enabled, error: null };
    startupChangeFailed = false;
    void startupQueue.set('startup', enabled, shown);
  }

  async function readStartupRegistration() {
    if (startupQueue.busy) return;
    let next: StartupRegistration;
    try {
      next = await invoke<StartupRegistration>('startup_registration');
    } catch {
      next = { enabled: null, error: 'Could not read startup registration. Reopen Settings to retry.' };
    }
    // A click while reading is newer than this answer.
    if (!startupQueue.busy) startup = next;
  }
</script>

{#snippet retry(message: string, load: () => void)}
  <div class="message-row">
    <p class="message error" role="alert">{message}</p>
    <Button variant="ghost" size="sm" onclick={load}>Try again</Button>
  </div>
{/snippet}

{#if open}
  <div class="pane">
    <div class="pane-inner">
      <h1 tabindex="-1" bind:this={heading}>Settings</h1>

      <section aria-labelledby="appearance-heading">
        <header>
          <h2 id="appearance-heading">Appearance</h2>
          <p>Colours for the rail, panes and window caption. Service pages keep their own look.</p>
        </header>
        <div class="group appearance">
          <ThemePicker labelledby="appearance-heading" />
          <RailPositionPicker />
        </div>
      </section>

      <section aria-labelledby="windows-heading">
        <header>
          <h2 id="windows-heading">Windows startup and tray</h2>
          <p>Choose what happens when you close the window or sign in to Windows.</p>
        </header>
        <div class="group">
          <div class="row">
            <div class="text">
              <Label for="close-to-tray">Close to system tray</Label>
              <p id="close-to-tray-help">
                {#if tray && !tray.trayAvailable}
                  System tray unavailable
                {:else}
                  {APP_NAME} keeps running in the tray when you close the window.
                {/if}
              </p>
            </div>
            <Switch id="close-to-tray" aria-describedby="close-to-tray-help"
              bind:checked={() => !!(tray?.trayAvailable && tray.closeToTray), (value) => setCloseToTray(value)}
              disabled={!tray?.trayAvailable} />
          </div>
          <div class="row">
            <div class="text">
              <Label for="start-in-tray">Start in the tray when I sign in to Windows</Label>
              <p id="start-in-tray-help">Opens quietly at sign-in and loads the services you choose below.</p>
            </div>
            <Switch id="start-in-tray" aria-describedby="start-in-tray-help"
              bind:checked={() => startup?.enabled === true, (value) => setStartupRegistration(value)}
              disabled={startup?.enabled == null} />
          </div>
          <div class="row">
            <div class="text">
              <Label for="taskbar-dot">Show an unread dot on the taskbar icon</Label>
              <p id="taskbar-dot-help">A small dot appears on {APP_NAME}'s taskbar icon when any service has something new.</p>
            </div>
            <Switch id="taskbar-dot" aria-describedby="taskbar-dot-help"
              bind:checked={() => tray?.taskbarDot === true, (value) => setTaskbarDot(value)}
              disabled={!tray} />
          </div>
        </div>
        {#if trayLoadFailed}
          {@render retry('Could not load the window setting.', loadTray)}
        {/if}
        {#if trayError}
          <p class="message error" role="alert">{trayError}</p>
        {/if}
        {#if startupChangeFailed}
          <div class="message-row">
            <p class="message error" role="alert">Could not change startup registration.</p>
            <Button variant="ghost" size="sm" onclick={openStartupSettings}>Open Startup apps</Button>
          </div>
        {:else if startup?.error}
          <p class="message error" role="alert">{startup.error}</p>
        {/if}
      </section>

      <section aria-labelledby="services-heading" class="services">
        <header>
          <h2 id="services-heading">Services</h2>
          <p>Selected services load when {APP_NAME} starts at Windows sign-in.</p>
        </header>
        <div class="group">
          <div class="service-row columns" aria-hidden="true">
            <span>Service</span>
            <span>Load at sign-in</span>
            <span>Desktop alerts</span>
          </div>
          {#each configurable as service (service.id)}
            {@const id = service.id}
            <div class="service-row">
              <span class="service-name">
                <img src={serviceIcon(id)} alt="" width="20" height="20" />
                {service.name}
              </span>
              <span class="service-option">
                <span class="option-label" aria-hidden="true">Load at sign-in</span>
                <Switch aria-label={`${service.name}, Load at sign-in`}
                  bind:checked={() => tray?.preloadChats.includes(id) ?? false, (value) => setPreloadChat(id, value)}
                  disabled={!tray} />
              </span>
              <span class="service-option">
                <span class="option-label" aria-hidden="true">Desktop alerts</span>
                <Switch aria-label={`${service.name}, Desktop alerts`}
                  bind:checked={() => !!alerts[id], (value) => setDesktopAlert(id, value)}
                  disabled={loadingAlerts} />
              </span>
            </div>
          {/each}
        </div>
        {#if preloadError}
          <p class="message error" role="alert">{preloadError}</p>
        {/if}
        {#if alertLoadFailed}
          {@render retry('Could not load desktop alert settings.', loadAlerts)}
        {/if}
        {#if alertError}
          <p class="message error" role="alert">{alertError}</p>
        {/if}
        <div class="group previews">
          <div class="row">
            <div class="text">
              <Label for="alert-previews">Show sender and message in alerts</Label>
              <p id="alert-previews-help">
                Alerts show who wrote and the start of their message. Windows keeps them in its notification
                centre, and anyone who can see your screen can read them. When off, alerts only say
                “New message”.
              </p>
            </div>
            <Switch id="alert-previews" aria-describedby="alert-previews-help"
              bind:checked={() => previews === true, (value) => setPreviews(value)}
              disabled={previews === undefined} />
          </div>
        </div>
        {#if previewLoadFailed}
          {@render retry('Could not load the message preview setting.', loadPreviews)}
        {/if}
        {#if previewError}
          <p class="message error" role="alert">{previewError}</p>
        {/if}
        {#if unconfigurable.length}
          <p class="message">{unconfigurable.join(' and ')} has no options yet.</p>
        {/if}
      </section>

      <section aria-labelledby="about-heading">
        <header>
          <h2 id="about-heading">About</h2>
        </header>
        <div class="group about">
          <div class="wordmark">
            <OrioleMark size={32} class="about-mark" />
            <div>
              <p class="app-name">{APP_NAME}</p>
              {#if version}<p class="version">Version {version}</p>{/if}
            </div>
          </div>
          <UpdateCheck />
          <p>{TAGLINE}</p>
          <p>Formerly Messaging.</p>
        </div>
      </section>
    </div>
  </div>
{/if}

<style>
  .pane {
    position: absolute;
    inset: 0;
    overflow: auto;
    scrollbar-width: thin;
    /* Space for the scrollbar is kept, so content never jumps sideways when it appears. */
    scrollbar-gutter: stable;
    background: var(--background);
    container-type: inline-size;
  }
  .pane-inner {
    width: min(100%, var(--pane-width));
    margin-inline: auto;
    padding: 40px clamp(20px, 5vw, 48px) 48px;
  }
  h1 {
    margin: 0 0 28px;
    font-family: var(--font-display);
    font-size: var(--text-title);
    font-weight: 600;
    letter-spacing: -0.02em;
    line-height: 1.2;
    text-wrap: balance;
  }
  h1:focus { outline: none; }
  section + section { margin-top: 32px; }
  header { margin-bottom: 10px; }
  h2 {
    margin: 0;
    font-size: var(--text-heading);
    font-weight: 600;
    line-height: 1.2;
    text-wrap: balance;
  }
  header p, .text p, .message, .about p {
    margin: 2px 0 0;
    color: var(--muted-foreground);
    font-size: var(--text-secondary);
  }
  header p, .text p {
    max-width: 65ch;
    text-wrap: pretty;
  }
  .message { margin-top: 8px; }
  .message-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
    margin-top: 4px;
  }
  .message-row .message { margin-top: 0; }
  .error { color: var(--destructive); }

  .group {
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--card);
  }

  .appearance { padding: 12px; }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 56px;
    padding: 10px 16px;
  }
  .row + .row, .service-row + .service-row { border-top: 1px solid var(--border); }
  .text { min-width: 0; }
  .text :global(label) { font-size: var(--text-body); font-weight: 500; }

  .service-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) repeat(2, 128px);
    align-items: center;
    gap: 8px;
    min-height: 48px;
    padding: 8px 16px;
  }
  .columns {
    min-height: 40px;
    border-radius: calc(var(--radius) - 1px) calc(var(--radius) - 1px) 0 0;
    background: var(--accent);
    color: var(--muted-foreground);
    font-size: var(--text-caption);
    font-weight: 600;
  }
  .columns span:not(:first-child) { text-align: center; }
  .service-name {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .service-name img { flex: none; width: 20px; height: 20px; }
  .service-option {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 16px;
  }
  .option-label { display: none; }

  .previews { margin-top: 12px; }

  .about { padding: 16px; }
  .wordmark {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 12px;
  }
  .wordmark :global(.about-mark) { color: var(--primary); }
  .about .app-name {
    margin: 0;
    color: var(--foreground);
    font-family: var(--font-display);
    font-size: var(--text-wordmark);
    font-weight: 600;
    letter-spacing: -0.02em;
    line-height: 1.2;
  }
  .about .version { margin: 0; font-variant-numeric: tabular-nums; }
  .about p + p { margin-top: 4px; }

  /* Narrow windows: stack each service's switches under its name. */
  @container (max-width: 560px) {
    .pane-inner { padding-block: 24px; }
    .columns { display: none; }
    .columns + .service-row { border-top: 0; }
    .service-row { grid-template-columns: minmax(0, 1fr); padding-block: 12px; }
    .service-name { font-weight: 600; }
    .service-option { justify-content: space-between; padding-inline-start: 30px; }
    .option-label { display: inline; color: var(--muted-foreground); font-size: var(--text-secondary); }
  }

  @media (forced-colors: active) {
    .group { border-color: CanvasText; }
  }
</style>
