<!-- The weather view. It shows a satellite image on the zoomed-out flight map. -->
<script lang="ts">
  import type { WeatherLayerStatus } from '#lib/client/index.js';

  import { onMount, untrack } from 'svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';

  import { getAppContext } from '#lib/app-context.js';
  import { closeControlSheet } from '#lib/control-sheet-history.js';
  import { reportViewport } from '#lib/map-viewport.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { zoomOut } from './camera';
  import { selectableImages, shownImage } from './images';
  import WeatherControls from './WeatherControls.svelte';

  const { client, mapState, replay } = getAppContext();

  let status = $state.raw<WeatherLayerStatus>({ image: null, pastImages: [], problem: null });
  /** The time of the selected past image in Unix milliseconds, or `null` for the newest image. */
  let selected = $state<number | null>(null);
  let now = $state(Date.now());
  const images = $derived(selectableImages(status));
  const image = $derived(shownImage(images, selected));

  $effect.pre(() => {
    mapState.satelliteImage = image ?? null;
  });

  onMount(() => {
    let clock = setInterval(() => (now = Date.now()), 10_000);
    let subscription = client.subscribeWeatherLayer(
      'satellite',
      (update) => (status = update),
      (error) => {
        console.warn('Could not subscribe to the satellite status', error);
        status = { image: null, pastImages: [], problem: 'unavailable' };
      },
    );
    return () => {
      clearInterval(clock);
      void subscription.close().catch((error: unknown) => {
        console.warn('Could not close the satellite status subscription', error);
      });
      mapState.satelliteImage = undefined;
    };
  });

  $effect(() => {
    let map = mapState.map;
    if (!map) return;
    let restore = untrack(() => zoomOut(map, mapState));
    let stopReports = reportViewport(map, setViewport);
    return () => {
      stopReports();
      setViewport(null);
      restore();
    };
  });

  // The satellite image does not match the time and the place of a replay.
  $effect(() => {
    if (replay.current) void goto(resolve('/'), { replace: true });
  });

  function setViewport(bounds: Parameters<typeof client.setWeatherViewport>[1]) {
    client
      .setWeatherViewport('satellite', bounds)
      .catch((error: unknown) => console.warn('Could not update the satellite viewport', error));
  }

  function loadSelected() {
    client
      .selectWeatherImage('satellite', selected)
      .catch((error: unknown) => console.warn('Could not select the satellite image', error));
  }
</script>

<WeatherControls
  {images}
  {image}
  problem={status.problem}
  {now}
  locale={getLocale()}
  onSelect={(time) => (selected = time)}
  onRelease={loadSelected}
  onClose={() => void closeControlSheet()}
/>
