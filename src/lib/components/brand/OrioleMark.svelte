<script lang="ts">
  // The Oriole mark (docs/brand/oriole-mark.svg) for surfaces inside the app.
  // The ring and bird use currentColor; the eye and wing are cut out with a
  // mask, so the surface shows through them in every theme.
  let { size = 24, title, class: className = '' }: { size?: number; title?: string; class?: string } = $props();

  const id = $props.id();
  const mask = `oriole-mark-${id}`;
  // The mark's viewBox is 88 x 132.
  let width = $derived(Math.round((size * 88) / 132));
</script>

<svg
  class="oriole-mark {className}"
  xmlns="http://www.w3.org/2000/svg"
  viewBox="52 36 88 132"
  {width}
  height={size}
  role={title ? 'img' : undefined}
  aria-hidden={title ? undefined : 'true'}
  focusable="false"
>
  {#if title}<title>{title}</title>{/if}
  <defs>
    <mask id={mask} maskUnits="userSpaceOnUse" x="52" y="36" width="88" height="132">
      <rect x="52" y="36" width="88" height="132" fill="white" />
      <g transform="translate(54.96 27.74) scale(0.76)">
        <path d="M44 60 C 54 58, 62 52, 66 44" fill="none" stroke="black" stroke-width="4.5" stroke-linecap="round" />
        <circle cx="78" cy="28" r="3.6" fill="black" />
      </g>
    </mask>
  </defs>
  <g mask="url(#{mask})">
    <path
      d="M67.75 137.02A32 32 0 1 1 80.98 150.25L62 158Z"
      fill="none"
      stroke="currentColor"
      stroke-width="13"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <path
      transform="translate(54.96 27.74) scale(0.76)"
      d="M10 70 C 26 70, 34 62, 40 50 C 46 36, 56 20, 72 18 C 82 17, 88 22, 90 28 L 102 32 L 90 36 C 88 58, 74 74, 52 76 C 38 77, 22 75, 10 70 Z"
      fill="currentColor"
    />
  </g>
</svg>

<style>
  .oriole-mark {
    display: block;
    flex: none;
    overflow: visible;
  }
  @media (forced-colors: active) {
    .oriole-mark { color: CanvasText; }
  }
</style>
