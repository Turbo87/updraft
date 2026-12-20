<script module lang="ts">
  import type { PastWeatherImage, WeatherLayer } from '#lib/client/index.js';

  import preview from '../../../.storybook/preview';
  import WeatherControls from './WeatherControls.svelte';

  const now = Date.UTC(2026, 11, 20, 12, 30);
  const times = Array.from({ length: 13 }, (_, index) => now - (125 - index * 10) * 60_000);

  const { Story } = preview.meta({
    title: 'Weather/Weather controls',
    component: WeatherControls,
    args: {
      layers: [layer('satellite', image(20)), layer('rain', image(5))],
      times,
      time: times[12],
      locale: 'en',
      now,
      onSelect: () => {},
      onRelease: () => {},
      onToggle: () => {},
      onClose: () => {},
    },
  });

  function image(ageMinutes: number, gaps: PastWeatherImage['gaps'] = null): PastWeatherImage {
    return { unixMilliseconds: now - ageMinutes * 60_000, tiles: [], gaps };
  }

  function layer(layer: WeatherLayer, image?: PastWeatherImage) {
    return { layer, visible: true, image, problem: null };
  }

  const satellite = layer('satellite', image(20));
  const rain = layer('rain', image(5));
  const past = { time: times[6] };
  const single = { times: [], time: undefined };
</script>

<Story name="Newest images" />
<Story
  name="Past images"
  args={{ ...past, layers: [layer('satellite', image(65)), layer('rain', image(65))] }}
/>
<Story
  name="Past image loading"
  args={{ ...past, layers: [layer('satellite', image(65, 'loading')), layer('rain', image(65))] }}
/>
<Story name="Rain off" args={{ layers: [satellite, { ...rain, visible: false }] }} />
<Story
  name="Offline"
  args={{
    layers: [
      { ...satellite, problem: 'offline' },
      { ...rain, problem: 'offline' },
    ],
  }}
/>
<Story
  name="No radar coverage"
  args={{ layers: [satellite, { ...layer('rain'), problem: 'noCoverage' }] }}
/>
<Story
  name="Image of another day"
  args={{ ...single, layers: [layer('satellite', image(1440))] }}
/>
<Story name="Loading" args={{ ...single, layers: [layer('satellite'), layer('rain')] }} />
