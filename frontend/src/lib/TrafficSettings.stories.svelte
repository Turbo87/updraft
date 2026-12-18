<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import TrafficSettings from './TrafficSettings.svelte';

  const { Story } = defineMeta({
    title: 'Screens/TrafficSettings',
    component: TrafficSettings,
    args: {
      enabled: true,
      setEnabled: async () => {},
      ognTraffic: true,
      setOgnTraffic: async () => {},
      relativeAltitudeDistance: 10_000,
      distanceUnit: 'km',
      setRelativeAltitudeDistance: async () => {},
      trailMode: 'vario',
      setTrailMode: async () => {},
    },
  });
</script>

<Story name="Correction enabled" />
<Story name="Correction disabled" args={{ enabled: false }} />
<Story name="Nautical miles" args={{ distanceUnit: 'nm' }} />
