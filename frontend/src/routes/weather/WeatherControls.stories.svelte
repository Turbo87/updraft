<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import WeatherControls from './WeatherControls.svelte';

  const now = Date.UTC(2026, 11, 20, 12, 30);

  const { Story } = defineMeta({
    title: 'Weather/Weather controls',
    component: WeatherControls,
    args: {
      images: [],
      image: undefined,
      problem: null,
      locale: 'en',
      now,
      onSelect: () => {},
      onRelease: () => {},
      onClose: () => {},
    },
  });

  function image(ageMinutes: number) {
    return { unixMilliseconds: now - ageMinutes * 60_000, tiles: [], gaps: null };
  }

  const images = Array.from({ length: 13 }, (_, index) => image(140 - index * 10));
</script>

<Story name="Current image" args={{ images, image: images[12] }} />
<Story name="Old image offline" args={{ image: image(90), problem: 'offline' }} />
<Story name="Past image" args={{ images, image: images[6] }} />
<Story name="Past image loading" args={{ images, image: { ...images[6]!, gaps: 'loading' } }} />
<Story
  name="Past image not available"
  args={{ images, image: { ...images[6]!, gaps: 'unavailable' } }}
/>
<Story name="Image of another day" args={{ image: image(1440) }} />
<Story name="Loading" />
<Story name="No image" args={{ problem: 'unavailable' }} />
