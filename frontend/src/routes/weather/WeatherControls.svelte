<!--
@component
Shows the time of the weather images, the slider for past images, and the buttons above the map.

Without an image, the reason replaces the time. With several visible layers, the text names the layer
when it does not apply to all of them.
-->

<script lang="ts">
  import type { Attachment } from 'svelte/attachments';
  import type { PastWeatherImage, WeatherLayer, WeatherLayerStatus } from '#lib/client/index.js';

  import MapOverlayControl from '#lib/MapOverlayControl.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import StatusPill from '#lib/StatusPill.svelte';

  type LayerState = {
    layer: WeatherLayer;
    /** Whether the pilot turned the layer on. */
    visible: boolean;
    /** The image on the map, or `undefined` without an image. */
    image: PastWeatherImage | undefined;
    problem: WeatherLayerStatus['problem'];
  };

  type Props = {
    layers: LayerState[];
    /** The positions of the slider in Unix milliseconds, the oldest one first. */
    times: number[];
    /** The selected position, which is one of `times`, or `undefined` without any position. */
    time: number | undefined;
    locale: string;
    /** The current time in Unix milliseconds. */
    now: number;
    /**
     * The pilot moves the slider. `unixMilliseconds` is a past time, or `null` for the newest images.
     */
    onSelect: (unixMilliseconds: number | null) => void;
    /** The pilot stops moving the slider. */
    onRelease: () => void;
    onToggle: (layer: WeatherLayer) => void;
    onClose: () => void;
    /** Runs for each element that covers a part of the map. */
    covering?: Attachment;
  };

  type Text = { label: string; loading?: boolean };

  let {
    layers,
    times,
    time,
    locale,
    now,
    onSelect,
    onRelease,
    onToggle,
    onClose,
    covering,
  }: Props = $props();

  const icons = { satellite: 'i-mdi-cloud', rain: 'i-mdi-weather-pouring' };
  const visibleLayers = $derived(layers.filter(({ visible }) => visible));
  const texts = $derived([
    ...combine(({ image }) => (image ? { label: formatTime(image.unixMilliseconds) } : null), ' '),
    ...combine(reason, ': '),
  ]);

  function layerName(layer: WeatherLayer): string {
    return layer === 'satellite' ? m.weather_satellite() : m.weather_rain();
  }

  /** Returns one text if it is the same for all visible layers, or the texts with the layer names. */
  function combine(getText: (state: LayerState) => Text | null, separator: string): Text[] {
    let texts = visibleLayers.map(getText);
    let [first] = texts;
    if (first && texts.every((text) => text?.label === first.label)) return [first];
    return visibleLayers.flatMap(({ layer }, index) => {
      let text = texts[index];
      return text ? [{ ...text, label: `${layerName(layer)}${separator}${text.label}` }] : [];
    });
  }

  /** Returns why a layer has no image, gaps, or no newer images. */
  function reason({ image, problem }: LayerState): Text | null {
    if (problem === 'noCoverage') return { label: m.weather_no_coverage() };
    if (problem === 'offline') return { label: m.weather_offline() };
    if (image ? image.gaps === 'unavailable' : problem === 'unavailable') {
      return { label: m.weather_no_image() };
    }
    let loading = !image || image.gaps === 'loading';
    return loading ? { label: m.weather_loading(), loading } : null;
  }

  function select(position: number) {
    onSelect(position < times.length - 1 ? times[position]! : null);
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

<div class="status" role="status" {@attach covering}>
  {#each texts as { label, loading } (label)}
    <StatusPill {label} {loading} />
  {/each}
</div>
<div class="buttons" {@attach covering}>
  <MapOverlayControl icon="i-mdi-close" label={m.weather_close()} onClick={onClose} />
  {#each layers as { layer, visible } (layer)}
    <MapOverlayControl
      icon={icons[layer]}
      label={layerName(layer)}
      pressed={visible}
      onClick={() => onToggle(layer)}
    />
  {/each}
</div>
{#if time !== undefined && times.length > 1}
  <div class="slider" {@attach covering}>
    <input
      type="range"
      aria-label={m.weather_image_time()}
      aria-valuetext={formatTime(time)}
      min="0"
      max={times.length - 1}
      value={times.indexOf(time)}
      oninput={(event) => select(event.currentTarget.valueAsNumber)}
      onchange={onRelease}
    />
  </div>
{/if}

<style>
  .status,
  .buttons {
    position: absolute;
    top: calc(1rem + var(--safe-area-top));
  }

  .status {
    --status-pill-font-size: 1.25rem;
    left: calc(1rem + var(--safe-area-left));
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    /* Leaves the space for the buttons. */
    max-width: calc(
      100% - 3rem - var(--target-flight) - var(--safe-area-left) - var(--safe-area-right)
    );
  }

  .buttons {
    right: calc(1rem + var(--safe-area-right));
    display: grid;
    gap: var(--space-3);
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
