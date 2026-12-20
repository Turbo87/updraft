<!--
@component
Shows the time of the satellite image and the close button above the map.

Without an image, the reason replaces the time.
-->

<script lang="ts">
  import type { SatelliteStatus } from '#lib/client/index.js';

  import MapOverlayControl from '#lib/MapOverlayControl.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import StatusPill from '#lib/StatusPill.svelte';

  /** Cumulus clouds can change completely in this time. */
  const OLD_IMAGE_MILLISECONDS = 60 * 60_000;

  type Props = {
    status: SatelliteStatus;
    locale: string;
    /** The current time in Unix milliseconds. */
    now: number;
    onClose: () => void;
  };

  let { status, locale, now, onClose }: Props = $props();

  const offline = $derived(status.problem === 'offline');

  /** Returns `14:20 UTC`, or `19 Dec 14:20 UTC` for a time that is not today in UTC. */
  function formatTime(unixMilliseconds: number): string {
    let time = new Date(unixMilliseconds).toISOString();
    let clock = `${time.slice(11, 16)} UTC`;
    if (time.slice(0, 10) === new Date(now).toISOString().slice(0, 10)) return clock;
    let date = new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'short', timeZone: 'UTC' });
    return `${date.format(unixMilliseconds)} ${clock}`;
  }
</script>

<div class="status" role="status">
  {#if status.image}
    {@const { unixMilliseconds } = status.image}
    <StatusPill
      label={formatTime(unixMilliseconds)}
      tone={now - unixMilliseconds >= OLD_IMAGE_MILLISECONDS ? 'caution' : 'normal'}
    />
    {#if offline}<StatusPill label={m.weather_offline()} />{/if}
  {:else if offline}
    <StatusPill label={m.weather_offline()} />
  {:else if status.problem === 'unavailable'}
    <StatusPill label={m.weather_no_image()} />
  {:else}
    <StatusPill label={m.weather_loading()} loading />
  {/if}
</div>
<div class="close">
  <MapOverlayControl icon="i-mdi-close" label={m.weather_close()} onClick={onClose} />
</div>

<style>
  .status,
  .close {
    position: absolute;
    top: calc(1rem + var(--safe-area-top));
  }

  .status {
    --status-pill-font-size: 1.25rem;
    left: calc(1rem + var(--safe-area-left));
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    /* Leaves the space for the close button. */
    max-width: calc(
      100% - 3rem - var(--target-flight) - var(--safe-area-left) - var(--safe-area-right)
    );
  }

  .close {
    right: calc(1rem + var(--safe-area-right));
    pointer-events: auto;
  }
</style>
