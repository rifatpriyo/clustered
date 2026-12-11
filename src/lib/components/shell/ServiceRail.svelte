<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import DownloadIcon from '@lucide/svelte/icons/download';
  import SettingsIcon from '@lucide/svelte/icons/settings';
  import { APP_NAME } from '$lib/brand';
  import OrioleMark from '$lib/components/brand/OrioleMark.svelte';
  import { serviceIcon, type Service, type ServiceId } from '$lib/shell';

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
  let settingsLabel = $derived(settingsOpen ? 'Close Settings' : 'Settings');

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

  // The tooltip is a native Win32 popup so it is never clipped under a service page.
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

  /** Counts keep their own text ("5", "12+", "99+"). Anything without a digit shows a dot. */
  function badgeText(badge: string) {
    return /\d/.test(badge) ? badge : '';
  }
</script>

<svelte:window onblur={dismissTooltip} onkeydown={(event) => {
  if (event.key === 'Escape') dismissTooltip();
}} />

{#snippet ring()}
  <!-- The icon's bubble: a thick ring with round caps, travelling around the tile. -->
  <svg class="ring" viewBox="0 0 40 40" aria-hidden="true" focusable="false">
    <circle class="track" cx="20" cy="20" r="18" vector-effect="non-scaling-stroke" />
    <circle class="arc" cx="20" cy="20" r="18" pathLength="100" stroke-dasharray="28 72" vector-effect="non-scaling-stroke" />
  </svg>
{/snippet}

<nav class="rail" aria-label="{APP_NAME} navigation">
  <div class="brand" aria-hidden="true">
    <OrioleMark size={22} />
  </div>
  <div class="services" onscroll={() => { hovered = undefined; updateTooltip(); }}>
    {#each services as service (service.id)}
      {@const badge = unread[service.id]}
      <button
        type="button"
        class="tile"
        aria-current={!settingsOpen && !downloadsOpen && active === service.id ? 'true' : undefined}
        aria-busy={opening === service.id}
        aria-label={badge ? `${service.name}, ${badgeText(badge) ? `${badge} unread` : 'unread messages'}` : service.name}
        onpointerenter={(event) => hover(event, service.name)}
        onpointerleave={() => { hovered = undefined; updateTooltip(); }}
        onfocus={(event) => focus(event, service.name)}
        onblur={() => { focused = undefined; updateTooltip(); }}
        onclick={() => { dismissTooltip(); select(service); }}
      >
        <img src={serviceIcon(service.id)} alt="" draggable="false" />
        {#if opening === service.id}{@render ring()}{/if}
        {#if badge}
          {@const text = badgeText(badge)}
          <span class="badge" class:dot={!text} aria-hidden="true">{text}</span>
        {/if}
      </button>
    {/each}
  </div>

  <div class="spacer"></div>

  <button
    class="tile glyph"
    class:saving={activeDownloads > 0}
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
    <DownloadIcon size={21} strokeWidth={1.75} aria-hidden="true" />
    {#if activeDownloads > 0}{@render ring()}{/if}
    {#if activeDownloads}
      <span class="badge" aria-hidden="true">{activeDownloads > 99 ? '99+' : activeDownloads}</span>
    {/if}
  </button>
  <button
    class="tile glyph"
    type="button"
    aria-current={settingsOpen ? 'true' : undefined}
    aria-expanded={settingsOpen}
    aria-label={settingsLabel}
    bind:this={gear}
    onpointerenter={(event) => hover(event, settingsLabel)}
    onpointerleave={() => { hovered = undefined; updateTooltip(); }}
    onfocus={(event) => focus(event, settingsLabel)}
    onblur={() => { focused = undefined; updateTooltip(); }}
    onclick={() => { dismissTooltip(); toggleSettings(); }}
  >
    <SettingsIcon size={21} strokeWidth={1.75} aria-hidden="true" />
  </button>
</nav>

<style>
  .rail {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    min-height: 0;
    padding-block: 8px;
    background: var(--rail);
    box-shadow: inset -1px 0 var(--border);
  }

  /* The mark, quietly, in a band above the services. Decorative only. */
  .brand {
    display: grid;
    place-items: center;
    flex: none;
    width: var(--tile-size);
    height: var(--rail-mark-band);
    margin-top: -8px;
    border-bottom: 1px solid var(--border);
    color: var(--muted-foreground);
  }
  /* Short windows give the band's room back to the services. */
  @media (max-height: 599px) {
    .brand { display: none; }
  }

  .services {
    display: flex;
    flex-direction: column;
    gap: 6px;
    width: 100%;
    min-height: 0;
    overflow: hidden auto;
    /* Room for the focus ring and the selected marker inside the scrollport. */
    padding-block: 4px;
    padding-inline: calc((var(--rail-width) - var(--tile-size)) / 2);
    scrollbar-width: none;
  }
  .spacer { flex: 1 0 8px; }

  .tile {
    position: relative;
    display: grid;
    place-items: center;
    flex: none;
    width: var(--tile-size);
    height: var(--tile-size);
    padding: 0;
    border: 1px solid transparent;
    border-radius: var(--radius);
    background: transparent;
    color: var(--muted-foreground);
    cursor: pointer;
    transition:
      background-color var(--duration-fast) var(--motion-ease),
      border-color var(--duration-fast) var(--motion-ease),
      transform var(--duration-fast) var(--motion-ease);
  }
  .tile:hover { background: var(--accent); color: var(--foreground); }
  .tile:active { transform: scale(0.97); }
  .tile:focus-visible {
    outline: 2px solid var(--ring);
    outline-offset: 2px;
  }
  .tile[aria-current='true'] {
    background: var(--selected);
    border-color: var(--selected-border);
    color: var(--foreground);
  }
  /* The marker sits in the rail's left gutter, centred on the tile. */
  .tile[aria-current='true']::before {
    content: '';
    position: absolute;
    z-index: var(--z-marker);
    inset-block: 11px;
    left: calc((var(--rail-width) - var(--tile-size)) / -2);
    width: 3px;
    border-radius: 0 2px 2px 0;
    background: var(--primary);
  }

  img {
    width: var(--rail-icon);
    height: var(--rail-icon);
    pointer-events: none;
  }

  /* Opening and saving: a round-capped ring that travels around the icon. Static under reduced motion. */
  .tile[aria-busy='true'] { cursor: progress; }
  .ring {
    position: absolute;
    inset: 3px;
    width: calc(100% - 6px);
    height: calc(100% - 6px);
    overflow: visible;
    fill: none;
    stroke-width: var(--ring-stroke);
    animation: orbit 0.9s linear infinite;
    pointer-events: none;
  }
  .saving .ring {
    inset: 6px;
    width: calc(100% - 12px);
    height: calc(100% - 12px);
    animation-duration: 1.4s;
  }
  .ring .track { stroke: color-mix(in srgb, var(--primary) 18%, transparent); }
  .ring .arc { stroke: var(--primary); stroke-linecap: round; }
  @keyframes orbit { to { transform: rotate(360deg); } }

  .badge {
    position: absolute;
    z-index: var(--z-badge);
    top: -3px;
    right: -3px;
    min-width: 18px;
    height: 18px;
    padding-inline: 4px;
    border-radius: 999px;
    background: var(--primary);
    box-shadow: 0 0 0 2px var(--rail);
    color: var(--primary-foreground);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
    font-weight: 700;
    line-height: 18px;
    text-align: center;
  }
  .badge.dot {
    top: 2px;
    right: 2px;
    min-width: 10px;
    width: 10px;
    height: 10px;
    padding: 0;
  }

  @media (prefers-reduced-motion: reduce) {
    .tile { transition: background-color var(--duration-fast) linear, border-color var(--duration-fast) linear; }
    .tile:active { transform: none; }
    .ring { animation: none; }
    .ring .track { stroke: color-mix(in srgb, var(--primary) 55%, transparent); }
  }

  @media (forced-colors: active) {
    .rail { outline: 1px solid ButtonBorder; outline-offset: -1px; }
    .tile { color: ButtonText; }
    .tile[aria-current='true'] { border-color: Highlight; }
    .tile[aria-current='true']::before,
    .badge { background: Highlight; color: HighlightText; forced-color-adjust: none; }
    .ring { forced-color-adjust: none; }
    .ring .track, .ring .arc { stroke: Highlight; }
    .brand { color: CanvasText; }
  }
</style>
