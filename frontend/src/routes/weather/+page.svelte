<!-- The weather view. It shows satellite images and rain on the zoomed-out flight map. -->
<script lang="ts">
  import type { WeatherLayer, WeatherLayerStatus, WeatherViewport } from '#lib/client/index.js';

  import { onMount, untrack } from 'svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';

  import { getAppContext } from '#lib/app-context.js';
  import { closeControlSheet } from '#lib/control-sheet-history.js';
  import { reportViewport } from '#lib/map-viewport.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { showRegion } from './camera';
  import { selectableImages, selectableTimes, shownImage } from './images';
  import WeatherControls from './WeatherControls.svelte';

  const { client, mapState, replay } = getAppContext();

  const LAYERS: WeatherLayer[] = ['satellite', 'rain'];
  const NO_IMAGES: WeatherLayerStatus = { image: null, pastImages: [], problem: null };

  let statuses = $state.raw({ satellite: NO_IMAGES, rain: NO_IMAGES });
  /** The time that the pilot selected in Unix milliseconds, or `null` for the newest images. */
  let selected = $state<number | null>(null);
  /** The value of `selected` when the pilot released the slider. */
  let released = $state<number | null>(null);
  let now = $state(Date.now());

  const images = $derived({
    satellite: selectableImages(statuses.satellite),
    rain: selectableImages(statuses.rain),
  });
  const visibleLayers = $derived(LAYERS.filter((layer) => mapState.weatherLayers[layer]));
  const times = $derived(selectableTimes(visibleLayers.map((layer) => images[layer])));
  const time = $derived(selectedPosition(selected));
  const releasedTime = $derived(selectedPosition(released));
  const layers = $derived(
    LAYERS.map((layer) => ({
      layer,
      visible: mapState.weatherLayers[layer],
      image: shownImage(images[layer], time),
      problem: statuses[layer].problem,
    })),
  );

  $effect.pre(() => {
    let [satellite, rain] = layers.map(({ visible, image }) => (visible && image) || null);
    mapState.weatherImages = { satellite: satellite!, rain: rain! };
  });

  onMount(() => {
    let clock = setInterval(() => (now = Date.now()), 10_000);
    let subscriptions = LAYERS.map((layer) =>
      client.subscribeWeatherLayer(
        layer,
        (status) => (statuses = { ...statuses, [layer]: status }),
        (error) => {
          console.warn('Could not subscribe to the weather layer', error);
          statuses = { ...statuses, [layer]: { ...NO_IMAGES, problem: 'unavailable' } };
        },
      ),
    );
    return () => {
      clearInterval(clock);
      for (let subscription of subscriptions) {
        void subscription.close().catch((error: unknown) => {
          console.warn('Could not close the weather layer subscription', error);
        });
      }
      mapState.weatherImages = undefined;
    };
  });

  $effect(() => {
    let map = mapState.map;
    if (map) return untrack(() => showRegion(map, mapState));
  });

  // The shell does not load a hidden layer for the visible map. It also forgets the selection, so
  // each layer gets the selection after its viewport.
  for (let layer of LAYERS) {
    $effect(() => {
      let map = mapState.map;
      if (!map || !mapState.weatherLayers[layer]) return;
      let stopReports = reportViewport(map, (bounds) => {
        setViewport(layer, { bounds, zoom: map.getZoom() });
      });
      return () => {
        stopReports();
        setViewport(layer, null);
      };
    });
    $effect(() => {
      if (mapState.map && mapState.weatherLayers[layer]) selectImage(layer, releasedTime);
    });
  }

  // The weather does not match the time and the place of a replay.
  $effect(() => {
    if (replay.current) void goto(resolve('/'), { replace: true });
  });

  /**
   * Returns the position of the slider for a selected time, or `null` for the newest images.
   *
   * After the time has left the range, this is the oldest position.
   */
  function selectedPosition(selected: number | null): number | null {
    let position = times.find((time) => selected !== null && time >= selected);
    return position === times.at(-1) ? null : (position ?? null);
  }

  function setViewport(layer: WeatherLayer, viewport: WeatherViewport | null) {
    client
      .setWeatherViewport(layer, viewport)
      .catch((error: unknown) => console.warn('Could not update the weather viewport', error));
  }

  function selectImage(layer: WeatherLayer, unixMilliseconds: number | null) {
    client
      .selectWeatherImage(layer, unixMilliseconds)
      .catch((error: unknown) => console.warn('Could not select the weather image', error));
  }
</script>

<WeatherControls
  {layers}
  {times}
  time={time ?? times.at(-1)}
  {now}
  locale={getLocale()}
  onSelect={(time) => (selected = time)}
  onRelease={() => (released = selected)}
  onToggle={(layer) => (mapState.weatherLayers[layer] = !mapState.weatherLayers[layer])}
  onClose={() => void closeControlSheet()}
  covering={(element) => {
    mapState.weatherControls.add(element);
    return () => mapState.weatherControls.delete(element);
  }}
/>
