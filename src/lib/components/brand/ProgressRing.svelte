<script lang="ts">
  // Marks files being saved and updates being checked or installed. A service
  // that is opening uses ServiceIconFill instead. The ring is the app icon's chat bubble as a round-capped
  // arc travelling around a faint track. Decorative only: the text or
  // aria-busy beside it says what is happening.
  //
  // It fades in after 200 ms, so work that finishes sooner shows nothing.
  // Under reduced motion it holds still and pulses, so it never looks stalled.
  let {
    size,
    stroke,
    class: className = '',
  }: {
    /** Pixels. Leave it out to fill the parent. */
    size?: number;
    /** Stroke width in pixels. Defaults to --ring-stroke, or 2 at 16 px and below. */
    stroke?: number;
    class?: string;
  } = $props();

  let width = $derived(stroke ?? (size !== undefined && size <= 16 ? 2 : undefined));
</script>

<svg
  class="progress-ring {className}"
  class:fill={size === undefined}
  class:custom-stroke={width !== undefined}
  width={size}
  height={size}
  viewBox="0 0 40 40"
  aria-hidden="true"
  focusable="false"
>
  <g class="pulse">
    <circle class="track" cx="20" cy="20" r="18" stroke-width={width} vector-effect="non-scaling-stroke" />
    <circle
      class="arc"
      cx="20"
      cy="20"
      r="18"
      pathLength="100"
      stroke-dasharray="28 72"
      stroke-width={width}
      vector-effect="non-scaling-stroke"
    />
  </g>
</svg>

<style>
  .progress-ring {
    flex: none;
    overflow: visible;
    fill: none;
    pointer-events: none;
    animation:
      orbit 0.9s linear infinite,
      ring-appear var(--duration-fast) ease 200ms both;
  }
  .fill { width: 100%; height: 100%; }
  /* A stroke-width attribute is a presentation hint, so CSS sets the default only when none is given. */
  .progress-ring:not(.custom-stroke) circle { stroke-width: var(--ring-stroke); }
  .track { stroke: color-mix(in srgb, var(--primary) 18%, transparent); }
  .arc { stroke: var(--primary); stroke-linecap: round; }

  @keyframes orbit { to { transform: rotate(360deg); } }
  @keyframes ring-appear { from { opacity: 0; } }
  @keyframes ring-pulse { 50% { opacity: 0.45; } }

  @media (prefers-reduced-motion: reduce) {
    .progress-ring { animation: ring-appear var(--duration-fast) ease 200ms both; }
    .pulse { animation: ring-pulse 1.6s ease-in-out infinite; }
  }

  @media (forced-colors: active) {
    .progress-ring { forced-color-adjust: none; }
    .track, .arc { stroke: Highlight; }
  }
</style>
