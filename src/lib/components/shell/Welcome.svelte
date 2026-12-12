<script lang="ts">
  import { APP_NAME } from '$lib/brand';
  import OrioleMark from '$lib/components/brand/OrioleMark.svelte';
  import { serviceIcon, type Service, type ServiceId } from '$lib/shell';
  import ServiceIconFill from './ServiceIconFill.svelte';

  // Shown only while no service page covers the content area.
  let { services, opening, filling, select }: {
    services: Service[];
    opening: Service | null;
    filling: ServiceId | null;
    select: (service: Service) => void;
  } = $props();
</script>

{#if opening}
  <div class="opening" class:quiet={filling !== opening.id} role="status">
    <ServiceIconFill service={opening.id} size={40} filling={filling === opening.id} loading />
    <span>Opening {opening.name}…</span>
  </div>
{:else}
  <div class="start">
    <section class="welcome" aria-labelledby="welcome-heading">
      <OrioleMark size={40} class="mark" />
      <h1 id="welcome-heading">Welcome to {APP_NAME}</h1>
      <p>Pick a service to get started. Each one keeps its own sign-in.</p>
      <ul class="grid">
        {#each services as service (service.id)}
          <li>
            <button type="button" class="service" onclick={() => select(service)}>
              <img src={serviceIcon(service.id)} alt="" width="32" height="32" draggable="false" />
              <span>{service.name}</span>
            </button>
          </li>
        {/each}
      </ul>
    </section>
  </div>
{/if}

<style>
  .opening {
    display: flex;
    align-items: center;
    gap: 12px;
    color: var(--muted-foreground);
  }
  /* A service that is already loaded opens at once. This line appears only if
     that takes longer than 200 ms, so a quick open never flashes. */
  .quiet { animation: opening-appear var(--duration-fast) ease 200ms both; }
  @keyframes opening-appear { from { opacity: 0; } }
  /* Scrolls when the window is short, most of all under a top or bottom rail. */
  .start {
    position: absolute;
    inset: 0;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    overflow: auto;
    scrollbar-width: thin;
  }
  .welcome {
    margin: auto;
    width: min(100%, 600px);
    padding: 32px 20px;
    text-align: center;
  }
  .welcome :global(.mark) {
    margin: 0 auto 14px;
    color: var(--primary);
  }
  h1 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-display);
    font-weight: 600;
    letter-spacing: -0.02em;
    line-height: 1.2;
    text-wrap: balance;
  }
  p {
    max-width: 65ch;
    margin: 6px auto 24px;
    color: var(--muted-foreground);
    text-wrap: pretty;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(118px, 1fr));
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .service {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 16px 8px 12px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--card);
    color: var(--foreground);
    font: inherit;
    cursor: default;
    transition:
      background-color var(--duration-fast) ease,
      border-color var(--duration-fast) ease,
      transform var(--duration-fast) var(--ease-out);
  }
  .service img { width: 32px; height: 32px; object-fit: contain; }
  @media (hover: hover) and (pointer: fine) {
    .service:hover { background: var(--accent); border-color: var(--selected-border); }
  }
  @media (hover: hover) and (pointer: fine) and (prefers-reduced-motion: no-preference) {
    .service:hover img { animation: service-hop var(--duration-hop) var(--ease-out); }
  }
  .service:active { transform: scale(0.97); }
  .service span {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--text-secondary);
  }

  @media (prefers-reduced-motion: reduce) {
    .service:active { transform: none; }
  }
  @media (forced-colors: active) {
    .service { border-color: ButtonBorder; }
  }
</style>
