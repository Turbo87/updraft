<script module lang="ts">
  import { airspaceBand, airspaceOutlineStyle } from '#lib/map/airspace-style.js';
  import preview from '../../../../../.storybook/preview';
  import AltitudeBar from './AltitudeBar.svelte';

  const CONTROL_ZONE = 4;
  const RESTRICTED = 1;

  const at = (meters: number, stale = false) => ({ meters, stale });

  function colors(type: number) {
    return {
      outlineColor: airspaceOutlineStyle(type).color,
      fillColor: airspaceBand(type, 8)!.color,
    };
  }

  const { Story } = preview.meta({
    title: 'Airspace details/AltitudeBar',
    component: AltitudeBar,
    args: {
      limits: { lower: at(320), upper: at(930) },
      altitudeAgl: at(1200),
      ...colors(CONTROL_ZONE),
    },
    parameters: {
      docs: {
        description: {
          component:
            'The altitude bar shows an airspace in its map colors, the ownship altitude as a line, and the ground if it is near. An unlimited airspace has no upper edge. The bar shows a dash if it cannot place a limit.',
        },
      },
    },
  });
</script>

<Story name="Below" />
<Story name="Above, near the ground" args={{ limits: { lower: at(-Infinity), upper: at(-300) } }} />
<Story name="Inside" args={{ limits: { lower: at(-200), upper: at(1300) } }} />
<Story
  name="Unlimited"
  args={{ limits: { lower: at(-200), upper: at(Infinity) }, ...colors(RESTRICTED) }}
/>
<Story name="Stale" args={{ limits: { lower: at(320, true), upper: at(930, true) } }} />
<Story name="No data" args={{ limits: { lower: null, upper: null } }} />
