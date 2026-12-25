<!--
@component
A row that opens the flight of today on WeGlide, with the name and the profile picture of a known
pilot. The row has the height `--weglide-link-height`.
-->

<script lang="ts">
  import type { WeglidePilot } from '#lib/client/index.js';
  import type { RadioId } from '#lib/protocol/generated/RadioId.js';

  import ExternalLink from '#lib/ExternalLink.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    /** WeGlide uses the radio ID as the ID of the flight of today. */
    radioId: RadioId;
    pilot: WeglidePilot | null;
    /** The URL of the profile picture. `null` shows an icon. */
    picture: string | null;
  };

  let { radioId, pilot, picture }: Props = $props();
</script>

<div>
  <ExternalLink class="weglide-link" href="https://www.weglide.org/live/{radioId}">
    <span class="picture">
      {#if picture}
        <img src={picture} alt="" />
      {:else}
        <span class={pilot ? 'i-mdi-account' : 'i-mdi-map-marker-path'} aria-hidden="true"></span>
      {/if}
    </span>
    <span class="text">
      <span class="name">{pilot?.name ?? m.weglide_live_flight()}</span>
      <span class="destination">
        {pilot ? m.weglide_pilot_description() : m.weglide_live_description()}
      </span>
    </span>
    <span class="i-mdi-open-in-new icon" aria-hidden="true"></span>
  </ExternalLink>
</div>

<style>
  div :global(.weglide-link) {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    height: var(--weglide-link-height);
    padding-inline: var(--space-2) var(--space-3);
    border-radius: var(--radius-card);
    background: var(--color-control-surface-raised);
    color: var(--color-text);
    text-decoration: none;
  }

  div :global(.weglide-link:active) {
    background: var(--color-control-surface-raised-pressed);
  }

  div :global(.weglide-link:focus-visible) {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  .picture {
    display: grid;
    flex: none;
    place-items: center;
    width: 2.75rem;
    height: 2.75rem;
    overflow: hidden;
    border-radius: 50%;
    background: var(--color-action-secondary-surface-pressed);
    color: var(--color-action-secondary-text);
    font-size: 1.625rem;
  }

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .text {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  .name {
    overflow: hidden;
    font: var(--text-row-label);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .destination {
    color: var(--color-normal-text);
    font: var(--text-row-detail);
  }

  .icon {
    flex: none;
    color: var(--color-text-muted);
    font-size: 1.375rem;
  }
</style>
