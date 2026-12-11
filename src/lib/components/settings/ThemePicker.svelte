<script lang="ts">
  // Theme picker: one radio card per theme, each with a live preview.
  import { RadioGroup as RadioGroupPrimitive } from 'bits-ui';
  import CheckIcon from '@lucide/svelte/icons/check';
  import { RadioGroup } from '$lib/components/ui/radio-group';
  import { THEME_OPTIONS, isThemeChoice, theme } from '$lib/theme.svelte';
  import ThemePreview from './ThemePreview.svelte';

  let { labelledby }: { labelledby: string } = $props();
</script>

<div class="picker-container">
<RadioGroup
  class="picker"
  aria-labelledby={labelledby}
  bind:value={() => theme.choice, (value) => { if (isThemeChoice(value)) theme.set(value); }}
>
  {#each THEME_OPTIONS as option (option.id)}
    <RadioGroupPrimitive.Item value={option.id} class="option" aria-label={`${option.name}. ${option.description}`}>
      {#snippet children({ checked })}
        <span class="frame">
          {#if option.id === 'system'}
            <span class="split">
              <ThemePreview theme="paper" />
              <ThemePreview theme="oriole" />
            </span>
          {:else}
            <ThemePreview theme={option.id} />
          {/if}
          {#if checked}
            <span class="check"><CheckIcon size={14} strokeWidth={2} /></span>
          {/if}
        </span>
        <span class="name">{option.name}</span>
        <span class="description">{option.description}</span>
      {/snippet}
    </RadioGroupPrimitive.Item>
  {/each}
</RadioGroup>
</div>
{#if theme.error}
  <p class="error" role="alert">{theme.error}</p>
{/if}

<style>
  /* Six cards: 3 across in two even rows when wide, 2 when medium, 1 in a 520 px window. */
  .picker-container { container-type: inline-size; }
  :global(.picker) {
    display: grid;
    grid-template-columns: 1fr;
    gap: 12px;
  }
  @container (min-width: 400px) { :global(.picker) { grid-template-columns: repeat(2, 1fr); } }
  @container (min-width: 560px) { :global(.picker) { grid-template-columns: repeat(3, 1fr); } }
  :global(.picker .option) {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    padding: 8px 8px 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--background);
    color: var(--foreground);
    font: inherit;
    text-align: start;
    cursor: default;
    transition:
      background-color var(--duration-fast) ease,
      border-color var(--duration-fast) ease,
      transform var(--duration-fast) var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    :global(.picker .option:hover) { background: var(--accent); }
  }
  /* Large cards press more subtly than tiles. */
  :global(.picker .option:active) { transform: scale(0.98); }
  :global(.picker .option[data-state='checked']) {
    border-color: var(--primary);
    box-shadow: inset 0 0 0 1px var(--primary);
  }
  :global(.picker .option:focus-visible) {
    outline: 2px solid var(--ring);
    outline-offset: 2px;
  }
  .frame {
    position: relative;
    display: block;
    height: 74px;
    margin-bottom: 6px;
    overflow: hidden;
    border: 1px solid var(--border);
    /* Concentric with the card: its 12 px corners less the 8 px padding. */
    border-radius: calc(var(--radius) - 8px);
  }
  .split {
    display: grid;
    grid-template-columns: 1fr 1fr;
    height: 100%;
  }
  .split :global(.preview:last-child) { grid-template-columns: 0 1fr; }
  .split :global(.preview:last-child .rail) { visibility: hidden; }
  .check {
    position: absolute;
    top: 6px;
    right: 6px;
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: var(--primary);
    color: var(--primary-foreground);
    box-shadow: 0 0 0 2px var(--card);
  }
  .name { font-weight: 600; }
  .description {
    color: var(--muted-foreground);
    font-size: var(--text-caption);
    line-height: 1.35;
  }
  .error {
    margin: 8px 0 0;
    color: var(--destructive);
    font-size: var(--text-secondary);
  }

  @media (prefers-reduced-motion: reduce) {
    :global(.picker .option:active) { transform: none; }
  }
  @media (forced-colors: active) {
    :global(.picker .option[data-state='checked']) { border: 2px solid Highlight; }
    .check { background: Highlight; color: HighlightText; }
  }
</style>
