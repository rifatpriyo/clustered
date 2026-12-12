<script lang="ts">
  // Sidebar position: one radio button per side of the window.
  import { RadioGroup as RadioGroupPrimitive } from 'bits-ui';
  import PanelBottomIcon from '@lucide/svelte/icons/panel-bottom';
  import PanelLeftIcon from '@lucide/svelte/icons/panel-left';
  import PanelRightIcon from '@lucide/svelte/icons/panel-right';
  import PanelTopIcon from '@lucide/svelte/icons/panel-top';
  import { RadioGroup } from '$lib/components/ui/radio-group';
  import { isRailPosition, railPosition } from '$lib/rail.svelte';

  const OPTIONS = [
    { id: 'left', name: 'Left', Icon: PanelLeftIcon },
    { id: 'top', name: 'Top', Icon: PanelTopIcon },
    { id: 'right', name: 'Right', Icon: PanelRightIcon },
    { id: 'bottom', name: 'Bottom', Icon: PanelBottomIcon },
  ] as const;
</script>

<div class="side-container">
  <h3 id="rail-position-label">Sidebar position</h3>
  <RadioGroup
    class="sides"
    orientation="horizontal"
    aria-labelledby="rail-position-label"
    bind:value={() => railPosition.current, (value) => { if (isRailPosition(value)) railPosition.set(value); }}
  >
    {#each OPTIONS as { id, name, Icon } (id)}
      <RadioGroupPrimitive.Item value={id} class="side">
        <Icon size={18} strokeWidth={1.75} aria-hidden="true" />
        {name}
      </RadioGroupPrimitive.Item>
    {/each}
  </RadioGroup>
</div>
{#if railPosition.error}
  <p class="error" role="alert">{railPosition.error}</p>
{/if}

<style>
  .side-container {
    container-type: inline-size;
    margin-top: 16px;
  }
  h3 {
    margin: 0 0 8px;
    font-size: var(--text-body);
    font-weight: 500;
    line-height: 1.2;
  }
  /* Four across, or two rows of two in a 520 px window. */
  :global(.sides) {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 8px;
  }
  @container (min-width: 480px) { :global(.sides) { grid-template-columns: repeat(4, 1fr); } }
  :global(.sides .side) {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    min-width: 0;
    min-height: 40px;
    padding: 8px 12px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--background);
    color: var(--foreground);
    font: inherit;
    cursor: default;
    transition:
      background-color var(--duration-fast) ease,
      border-color var(--duration-fast) ease,
      transform var(--duration-fast) var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    :global(.sides .side:hover) { background: var(--accent); }
  }
  :global(.sides .side:active) { transform: scale(0.97); }
  :global(.sides .side[data-state='checked']) {
    border-color: var(--primary);
    box-shadow: inset 0 0 0 1px var(--primary);
  }
  :global(.sides .side:focus-visible) {
    outline: 2px solid var(--ring);
    outline-offset: 2px;
  }
  .error {
    margin: 8px 0 0;
    color: var(--destructive);
    font-size: var(--text-secondary);
  }

  @media (prefers-reduced-motion: reduce) {
    :global(.sides .side:active) { transform: none; }
  }
  @media (forced-colors: active) {
    :global(.sides .side[data-state='checked']) { border: 2px solid Highlight; }
  }
</style>
