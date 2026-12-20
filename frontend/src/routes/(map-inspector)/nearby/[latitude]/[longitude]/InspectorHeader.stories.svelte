<script module lang="ts">
  import type { PositionInspection } from '#lib/client/index.js';

  import preview from '../../../../../../.storybook/preview';
  import InspectorHeader from './InspectorHeader.svelte';

  const { Story } = preview.meta({
    title: 'Map inspector/InspectorHeader',
    component: InspectorHeader,
    parameters: {
      docs: {
        description: {
          component:
            'The inspector header shows the distance from the ownship, the terrain elevation, and the arrival at the selected position as large values with small uppercase labels. The true bearing and the required L/D are smaller, on the right. A dash replaces a missing value. Without a GPS position, a notice replaces the values that need the ownship. The close button returns to the map. While the list is scrolled, the header is compact: one 48-pixel row without labels and with smaller values.',
        },
      },
    },
    args: {
      ownship: { distanceMeters: 12_400, bearingDegrees: 271 },
      units: { distance: 'km', altitude: 'm' },
      compact: false,
      onClose: () => {},
    },
  });

  const INSPECTION: PositionInspection = {
    terrainElevationMeters: 642,
    glide: {
      arrival: { marginMeters: 410, status: 'reachable' },
      requiredGlideRatio: 24,
      stale: false,
    },
  };
</script>

<Story name="With all values" args={{ inspection: INSPECTION }} />
<Story
  name="Below the reserve"
  args={{
    inspection: {
      terrainElevationMeters: 1250,
      glide: {
        arrival: { marginMeters: -800, status: 'unreachable' },
        requiredGlideRatio: null,
        stale: false,
      },
    },
  }}
/>
<Story
  name="Stale"
  args={{ inspection: { ...INSPECTION, glide: { ...INSPECTION.glide!, stale: true } } }}
/>
<Story
  name="Without altitude"
  args={{ inspection: { terrainElevationMeters: 642, glide: null } }}
/>
<Story
  name="Without terrain"
  args={{ inspection: { terrainElevationMeters: null, glide: null } }}
/>
<Story name="Before the first response" args={{ inspection: undefined }} />
<Story
  name="Without position"
  args={{ ownship: null, inspection: { terrainElevationMeters: 642, glide: null } }}
/>
<Story
  name="Without position and terrain"
  args={{ ownship: null, inspection: { terrainElevationMeters: null, glide: null } }}
/>
<Story name="Compact" args={{ compact: true, inspection: INSPECTION }} />
