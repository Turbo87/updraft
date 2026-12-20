<!--
@component
Shows the time of the satellite image, the slider for past images, and the close button above the map.

Without an image, the reason replaces the time.
-->

<script lang="ts">
  import type { PastSatelliteImage, SatelliteStatus } from '#lib/client/index.js';

  import MapOverlayControl from '#lib/MapOverlayControl.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import StatusPill from '#lib/StatusPill.svelte';

  /** Cumulus clouds can change completely in this time. */
  const OLD_IMAGE_MILLISECONDS = 60 * 60_000;

  type Props = {
    /** The images that the pilot can select, the oldest one first. */
    images: PastSatelliteImage[];
    /** The image on the map, which is one of `images`. */
    image: PastSatelliteImage | undefined;
    problem: SatelliteStatus['problem'];
    locale: string;
    /** The current time in Unix milliseconds. */
    now: number;
    /**
     * The pilot moves the slider. `unixMilliseconds` is the time of a past image, or `null` for the
     * newest image.
     */
    onSelect: (unixMilliseconds: number | null) => void;
    /** The pilot stops moving the slider. */
    onRelease: () => void;
    onClose: () => void;
  };

  let { images, image, problem, locale, now, onSelect, onRelease, onClose }: Props = $props();

  const offline = $derived(problem === 'offline');

  function select(position: number) {
    onSelect(position < images.length - 1 ? images[position]!.unixMilliseconds : null);
  }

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
  {#if image}
    {@const { unixMilliseconds, gaps } = image}
    <StatusPill
      label={formatTime(unixMilliseconds)}
      tone={now - unixMilliseconds >= OLD_IMAGE_MILLISECONDS ? 'caution' : 'normal'}
    />
    {#if offline}
      <StatusPill label={m.weather_offline()} />
    {:else if gaps === 'loading'}
      <StatusPill label={m.weather_loading()} loading />
    {:else if gaps === 'unavailable'}
      <StatusPill label={m.weather_no_image()} />
    {/if}
  {:else if offline}
    <StatusPill label={m.weather_offline()} />
  {:else if problem === 'unavailable'}
    <StatusPill label={m.weather_no_image()} />
  {:else}
    <StatusPill label={m.weather_loading()} loading />
  {/if}
</div>
<div class="close">
  <MapOverlayControl icon="i-mdi-close" label={m.weather_close()} onClick={onClose} />
</div>
{#if image && images.length > 1}
  <div class="slider">
    <input
      type="range"
      aria-label={m.weather_image_time()}
      aria-valuetext={formatTime(image.unixMilliseconds)}
      min="0"
      max={images.length - 1}
      value={images.indexOf(image)}
      oninput={(event) => select(event.currentTarget.valueAsNumber)}
      onchange={onRelease}
    />
  </div>
{/if}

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

  .slider {
    position: absolute;
    /* Leaves the space for the button that returns to the ownship. */
    right: calc(1rem + var(--target-flight) + var(--space-3) + var(--safe-area-right));
    bottom: calc(1rem + var(--safe-area-bottom));
    left: calc(1rem + var(--safe-area-left));
    max-width: 40rem;
    padding-inline: var(--space-5);
    border-radius: 999px;
    background: var(--color-map-overlay-scrim);
    pointer-events: auto;
  }

  input {
    display: block;
    width: 100%;
    height: var(--target-flight);
    margin: 0;
    accent-color: var(--color-focus-ring);
  }
</style>
