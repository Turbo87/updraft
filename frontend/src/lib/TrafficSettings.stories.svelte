<script module lang="ts">
  import preview from '../../.storybook/preview';
  import TrafficSettings from './TrafficSettings.svelte';

  const { Story } = preview.meta({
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
