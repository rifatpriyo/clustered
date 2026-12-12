<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import DownloadIcon from '@lucide/svelte/icons/download';
  import SettingsIcon from '@lucide/svelte/icons/settings';
  import { fade } from 'svelte/transition';
  import { APP_NAME } from '$lib/brand';
  import ProgressRing from '$lib/components/brand/ProgressRing.svelte';
  import { railPosition } from '$lib/rail.svelte';
  import type { Service, ServiceId } from '$lib/shell';
  import { tooltipDelay } from '$lib/tooltipDelay';
  import ServiceIconFill from './ServiceIconFill.svelte';

  let {
    services, active, opening, filling, unread, settingsOpen, downloadsOpen, activeDownloads,
    select, filled, toggleSettings, toggleDownloads,
  }: {
    services: Service[];
    active: ServiceId | null;
    opening: ServiceId | null;
    /** The service whose icon is filling with colour. It can outlast opening. */
    filling: ServiceId | null;
    unread: Partial<Record<ServiceId, string | null>>;
    settingsOpen: boolean;
    downloadsOpen: boolean;
    activeDownloads: number;
    select: (service: Service) => void;
    filled: (service: ServiceId) => void;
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
  let hideTimer: ReturnType<typeof setTimeout> | undefined;
  let showing = false;
  let hiddenAt: number | null = null;
  // Moving between tiles crosses a small gap. Waiting this long before hiding
  // lets the tooltip move to the next tile instead of blinking.
  const MOVE_GRACE = 80;

  export function focusSettings() {
    gear.focus();
  }

  export function focusDownloads() {
    downloads.focus();
  }

  // The tooltip always opens toward the content, whichever side the rail is on.
  const PLACEMENT = { left: 'right', right: 'left', top: 'below', bottom: 'above' } as const;
  type Tooltip = {
    text: string;
    left: number;
    top: number;
    right: number;
    bottom: number;
    placement: (typeof PLACEMENT)[keyof typeof PLACEMENT];
  };

  // The tooltip is a native Win32 popup so it is never clipped under a service page.
  function sendTooltip(tooltip: Tooltip | null) {
    void invoke('set_rail_tooltip', { tooltip }).catch(console.error);
  }

  function show(anchor: TooltipAnchor) {
    const rect = anchor.button.getBoundingClientRect();
    const scrollport = anchor.button.closest('.services')?.getBoundingClientRect();
    const scrolledOut = scrollport && (railPosition.horizontal
      ? rect.left < scrollport.left || rect.right > scrollport.right
      : rect.top < scrollport.top || rect.bottom > scrollport.bottom);
    if (scrolledOut) {
      hide();
      return;
    }
    // Sent straight to the new position: the native popup moves rather than blinks.
    const { left, top, right, bottom } = rect;
    sendTooltip({ text: anchor.text, left, top, right, bottom, placement: PLACEMENT[railPosition.current] });
    showing = true;
  }

  /** Hides the tooltip. A reset also makes the next one wait again. */
  function hide(reset = false) {
    clearTimeout(timer);
    clearTimeout(hideTimer);
    if (showing) sendTooltip(null);
    hiddenAt = reset ? null : showing ? Date.now() : hiddenAt;
    showing = false;
  }

  function updateTooltip() {
    clearTimeout(timer);
    clearTimeout(hideTimer);
    const anchor = hovered ?? focused;
    if (!anchor) {
      hideTimer = setTimeout(() => hide(), MOVE_GRACE);
      return;
    }
    const delay = tooltipDelay({ showing, hiddenAt }, Date.now(), !hovered);
    if (delay === 0) show(anchor);
    else timer = setTimeout(() => show(anchor), delay);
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

  /** Leaving the rail, scrolling, Esc, a click and window blur: hide now and wait again next time. */
  function dismissTooltip() {
    hovered = undefined;
    focused = undefined;
    hide(true);
  }

  /** An ordinary mouse wheel scrolls a horizontal rail sideways. */
  function wheel(event: WheelEvent & { currentTarget: HTMLElement }) {
    if (!railPosition.horizontal || event.ctrlKey || Math.abs(event.deltaY) <= Math.abs(event.deltaX)) return;
    event.preventDefault();
    event.currentTarget.scrollLeft += event.deltaY;
  }

  /** Counts keep their own text ("5", "12+", "99+"). Anything without a digit shows a dot. */
  function badgeText(badge: string) {
    return /\d/.test(badge) ? badge : '';
  }
</script>

<svelte:window onblur={dismissTooltip} onkeydown={(event) => {
  if (event.key === 'Escape') dismissTooltip();
}} />

<nav
  class="rail"
  class:horizontal={railPosition.horizontal}
  data-position={railPosition.current}
  aria-label="{APP_NAME} navigation"
  onpointerleave={() => { hovered = undefined; hide(true); if (focused) updateTooltip(); }}
>
  <div class="services" onwheel={wheel} onscroll={() => { hovered = undefined; focused = undefined; hide(true); }}>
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
        <ServiceIconFill
          service={service.id}
          size={28}
          filling={filling === service.id}
          loading={opening === service.id}
          onfilled={() => filled(service.id)}
        />
        {#if badge}
          {@const text = badgeText(badge)}
          <span class="badge" class:dot={!text} aria-hidden="true" in:fade={{ duration: 160 }}>{text}</span>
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
    <DownloadIcon size={22} strokeWidth={1.75} aria-hidden="true" />
    {#if activeDownloads > 0}<ProgressRing class="ring" />{/if}
    {#if activeDownloads}
      <span class="badge" aria-hidden="true" in:fade={{ duration: 160 }}>{activeDownloads > 99 ? '99+' : activeDownloads}</span>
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
    <SettingsIcon size={22} strokeWidth={1.75} aria-hidden="true" />
  </button>
</nav>

<style>
  .rail {
    grid-area: rail;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    min-height: 0;
    padding-block: 8px;
    background: var(--rail);
    /* One edge, facing the content. */
    box-shadow: inset -1px 0 var(--border);
  }
  .rail[data-position='right'] { box-shadow: inset 1px 0 var(--border); }
  .rail[data-position='top'] { box-shadow: inset 0 -1px var(--border); }
  .rail[data-position='bottom'] { box-shadow: inset 0 1px var(--border); }
  .rail.horizontal {
    flex-direction: row;
    min-width: 0;
    padding: 0 8px;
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
  .horizontal .services {
    flex-direction: row;
    width: auto;
    min-width: 0;
    height: 100%;
    overflow: auto hidden;
    padding-block: calc((var(--rail-width) - var(--tile-size)) / 2);
    padding-inline: 4px;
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
    cursor: default;
    transition:
      background-color var(--duration-fast) ease,
      border-color var(--duration-fast) ease,
      transform var(--duration-fast) var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    .tile:hover { background: var(--accent); color: var(--foreground); }
  }
  /* Only a service's icon bounces, once each time the pointer enters its tile.
     The tile itself stays still, so the tooltip and the badge do too. */
  @media (hover: hover) and (pointer: fine) and (prefers-reduced-motion: no-preference) {
    .tile:hover :global(.service-icon) { animation: service-hop var(--duration-hop) var(--ease-out); }
  }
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
  /* The marker sits in the rail's outer gutter, on the window's edge, centred on the tile. */
  .tile[aria-current='true']::before {
    --gutter: calc((var(--rail-width) - var(--tile-size)) / -2);
    content: '';
    position: absolute;
    z-index: var(--z-marker);
    inset-block: 12px;
    left: var(--gutter);
    width: 3px;
    border-radius: 0 2px 2px 0;
    background: var(--primary);
  }
  .rail[data-position='right'] .tile[aria-current='true']::before {
    right: var(--gutter);
    left: auto;
    border-radius: 2px 0 0 2px;
  }
  .rail.horizontal .tile[aria-current='true']::before {
    inset: var(--gutter) 12px auto;
    width: auto;
    height: 3px;
    border-radius: 0 0 2px 2px;
  }
  .rail[data-position='bottom'].horizontal .tile[aria-current='true']::before {
    inset: auto 12px var(--gutter);
    border-radius: 2px 2px 0 0;
  }

  .tile[aria-busy='true'] { cursor: progress; }
  /* Saving files: Oriole's progress ring around the Downloads icon. */
  .saving :global(.ring) {
    position: absolute;
    inset: 6px;
    width: calc(100% - 12px);
    height: calc(100% - 12px);
  }
  @media (prefers-reduced-motion: no-preference) {
    .saving :global(.ring) { animation-duration: 1.4s, var(--duration-fast); }
  }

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
    font-size: var(--text-badge);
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
  }

  @media (forced-colors: active) {
    .rail { outline: 1px solid ButtonBorder; outline-offset: -1px; }
    .tile { color: ButtonText; }
    .tile[aria-current='true'] { border-color: Highlight; }
    .tile[aria-current='true']::before,
    .badge { background: Highlight; color: HighlightText; forced-color-adjust: none; }
  }
</style>
