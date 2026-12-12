<script lang="ts">
  // A service's icon, and its loading indicator. While filling, the icon turns
  // black and white and a coloured copy rises over it, bottom to top. If the
  // service is still loading after that, the coloured copy breathes.
  // Decorative only: the text or aria-busy beside it says what is happening.
  import { serviceIcon, type ServiceId } from '$lib/shell';

  let {
    service,
    size,
    filling = false,
    loading = false,
    onfilled,
  }: {
    service: ServiceId;
    /** Pixels: 28 on the rail, 40 on the start screen. */
    size: 28 | 40;
    filling?: boolean;
    loading?: boolean;
    /** The fill has finished and so has loading. */
    onfilled?: () => void;
  } = $props();

  // Runs when the fill ends, then once per breath. Waiting for a whole breath
  // means the icon always settles at full opacity instead of jumping to it.
  function settle() {
    if (!loading) onfilled?.();
  }
</script>

<span class="service-icon" class:filling data-size={size} aria-hidden="true">
  <img class="base" src={serviceIcon(service)} alt="" draggable="false" />
  {#if filling}
    <img
      class="fill"
      src={serviceIcon(service)}
      alt=""
      draggable="false"
      onanimationend={settle}
      onanimationiteration={settle}
    />
  {/if}
</span>

<style>
  .service-icon {
    position: relative;
    display: block;
    flex: none;
    width: var(--rail-icon);
    height: var(--rail-icon);
    pointer-events: none;
  }
  .service-icon[data-size='40'] { width: 40px; height: 40px; }
  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }

  .filling .base { filter: grayscale(1); opacity: 0.7; }
  .fill {
    animation:
      fill-rise var(--duration-fill) var(--ease-out) both,
      fill-breathe 1.2s ease-in-out var(--duration-fill) infinite;
  }
  @keyframes fill-rise {
    from { clip-path: inset(100% 0 0 0); }
    to { clip-path: inset(0); }
  }
  @keyframes fill-breathe { 50% { opacity: 0.65; } }

  /* No sweep and no breathing: the colour fades in and stays. The still
     animation keeps the same events coming, so loading ends the same way. */
  @media (prefers-reduced-motion: reduce) {
    .fill {
      animation:
        fill-fade var(--duration-fill) var(--ease-out) both,
        fill-still 1.2s linear var(--duration-fill) infinite;
    }
  }
  @keyframes fill-fade {
    from { opacity: 0; }
    to { opacity: 1; }
  }
  @keyframes fill-still { from, to { opacity: 1; } }

  @media (forced-colors: active) {
    .filling .base { filter: none; opacity: 1; }
  }
</style>
