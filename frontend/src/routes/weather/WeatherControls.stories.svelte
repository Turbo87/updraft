<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import WeatherControls from './WeatherControls.svelte';

  const now = Date.UTC(2026, 11, 20, 12, 30);

  const { Story } = defineMeta({
    title: 'Weather/Weather controls',
    component: WeatherControls,
    args: { locale: 'en', now, onClose: () => {} },
  });

  function image(ageMinutes: number) {
    return { unixMilliseconds: now - ageMinutes * 60_000, tiles: [] };
  }
</script>

<Story name="Current image" args={{ status: { image: image(20), problem: null } }} />
<Story name="Old image offline" args={{ status: { image: image(90), problem: 'offline' } }} />
<Story name="Image of another day" args={{ status: { image: image(1440), problem: null } }} />
<Story name="Loading" args={{ status: { image: null, problem: null } }} />
<Story name="No image" args={{ status: { image: null, problem: 'unavailable' } }} />
