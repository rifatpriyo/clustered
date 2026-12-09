<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { serviceIcon, type Service, type ServiceId } from '../shell';

  let {
    services, active, opening, unread, settingsOpen, downloadsOpen, activeDownloads,
    select, toggleSettings, toggleDownloads,
  }: {
    services: Service[];
    active: ServiceId | null;
    opening: ServiceId | null;
    unread: Partial<Record<ServiceId, string | null>>;
    settingsOpen: boolean;
    downloadsOpen: boolean;
    activeDownloads: number;
    select: (service: Service) => void;
    toggleSettings: () => void;
    toggleDownloads: () => void;
  } = $props();

  let downloadsLabel = $derived.by(() => {
    const action = downloadsOpen ? 'Close Downloads' : 'Downloads';
    if (!activeDownloads) return action;
    return `${action}, ${activeDownloads} in progress`;
  });

  let gear: HTMLButtonElement;
  let downloads: HTMLButtonElement;
  type TooltipAnchor = { button: HTMLButtonElement; text: string };
  let hovered: TooltipAnchor | undefined;
  let focused: TooltipAnchor | undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;

  export function focusSettings() {
    gear.focus();
  }

  export function focusDownloads() {
    downloads.focus();
  }

  function sendTooltip(tooltip: { text: string; x: number; y: number } | null) {
    void invoke('set_rail_tooltip', { tooltip }).catch(console.error);
  }

  function updateTooltip() {
    clearTimeout(timer);
    sendTooltip(null);
    const anchor = hovered ?? focused;
    if (!anchor) return;
    timer = setTimeout(() => {
      const rect = anchor.button.getBoundingClientRect();
      const scrollport = anchor.button.closest('.services')?.getBoundingClientRect();
      if (scrollport && (rect.top < scrollport.top || rect.bottom > scrollport.bottom)) return;
      sendTooltip({ text: anchor.text, x: rect.right + 12, y: rect.top + 12 });
    }, hovered ? 350 : 0);
  }

  function hover(event: PointerEvent & { currentTarget: HTMLButtonElement }, text: string) {
    if (event.pointerType === 'touch') return;
    hovered = { button: event.currentTarget, text };
    updateTooltip();
  }

  function focus(event: FocusEvent & { currentTarget: HTMLButtonElement }, text: string) {
    if (!event.currentTarget.matches(':focus-visible')) return;
    focused = { button: event.currentTarget, text };
    updateTooltip();
  }

  function dismissTooltip() {
    hovered = undefined;
    focused = undefined;
    updateTooltip();
  }
</script>

<svelte:window onblur={dismissTooltip} onkeydown={(event) => {
  if (event.key === 'Escape') dismissTooltip();
}} />

<nav class="rail" aria-label="Messaging navigation">
  <div class="services" onscroll={() => { hovered = undefined; updateTooltip(); }}>
    {#each services as service (service.id)}
      {@const badge = unread[service.id]}
      <button
        type="button"
        aria-current={!settingsOpen && !downloadsOpen && active === service.id ? 'true' : undefined}
        aria-busy={opening === service.id}
        aria-label={badge ? `${service.name}, ${badge} unread` : service.name}
        onpointerenter={(event) => hover(event, service.name)}
        onpointerleave={() => { hovered = undefined; updateTooltip(); }}
        onfocus={(event) => focus(event, service.name)}
        onblur={() => { focused = undefined; updateTooltip(); }}
        onclick={() => { dismissTooltip(); select(service); }}
      >
        <img src={serviceIcon(service.id)} alt="" draggable="false" />
        {#if badge}
          <span class="badge" aria-hidden="true">{badge}</span>
        {/if}
      </button>
    {/each}
  </div>
  <button
    class="downloads"
    type="button"
    aria-current={downloadsOpen ? 'true' : undefined}
    aria-expanded={downloadsOpen}
    aria-label={downloadsLabel}
    bind:this={downloads}
    onpointerenter={(event) => hover(event, downloadsLabel)}
    onpointerleave={() => { hovered = undefined; updateTooltip(); }}
    onfocus={(event) => focus(event, downloadsLabel)}
    onblur={() => { focused = undefined; updateTooltip(); }}
    onclick={() => { dismissTooltip(); toggleDownloads(); }}
  >
    <img src={serviceIcon('downloads')} alt="" draggable="false" />
    {#if activeDownloads}
      <span class="badge" aria-hidden="true">{activeDownloads > 99 ? '99+' : activeDownloads}</span>
    {/if}
  </button>
  <button
    class="gear"
    type="button"
    aria-current={settingsOpen ? 'true' : undefined}
    aria-expanded={settingsOpen}
    aria-label={settingsOpen ? 'Close Settings' : 'Settings'}
    bind:this={gear}
    onpointerenter={(event) => hover(event, settingsOpen ? 'Close Settings' : 'Settings')}
    onpointerleave={() => { hovered = undefined; updateTooltip(); }}
    onfocus={(event) => focus(event, settingsOpen ? 'Close Settings' : 'Settings')}
    onblur={() => { focused = undefined; updateTooltip(); }}
    onclick={() => { dismissTooltip(); toggleSettings(); }}
  >
    <img src={serviceIcon('settings')} alt="" draggable="false" />
  </button>
</nav>

<style>
  .rail {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    min-height: 0;
    padding-block: 8px;
    background: var(--chrome);
    box-shadow: inset -1px 0 var(--separator);
  }

  .services {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    width: 100%;
    min-height: 0;
    overflow: hidden auto;
    padding-block: 4px;
    scrollbar-width: thin;
  }

  .services button {
    margin-inline-start: calc((var(--rail-width) - var(--tile-size)) / 2);
  }

  button {
    display: grid;
    position: relative;
    place-items: center;
    flex: none;
    width: var(--tile-size);
    height: var(--tile-size);
    padding: 0;
    border: 1px solid transparent;
    border-radius: var(--control-radius);
    background: transparent;
    cursor: pointer;
  }

  button:hover { background: #272e2b; }
  button[aria-busy='true'] { cursor: progress; }
  button[aria-current='true'] {
    background: #26362f;
    border-color: #45594e;
  }
  button[aria-current='true']::before {
    content: '';
    position: absolute;
    inset-block: 11px;
    left: -11px;
    width: 3px;
    border-radius: 0 2px 2px 0;
    background: var(--accent);
  }

  img { width: 26px; height: 26px; }
  .downloads { margin-top: auto; }
  .gear img, .downloads img { width: 22px; height: 22px; }

  .badge {
    position: absolute;
    top: 0;
    right: 0;
    min-width: 16px;
    padding-inline: 3px;
    border-radius: 8px;
    background: var(--accent);
    color: #143026;
    font-size: 10px;
    font-variant-numeric: tabular-nums;
    font-weight: 650;
    line-height: 16px;
  }

  @media (forced-colors: active) {
    .rail { outline: 1px solid ButtonBorder; outline-offset: -1px; }
    button[aria-current='true'] { border-color: Highlight; }
  }
</style>
