<script module lang="ts">
  import { engineRunFixture } from '#lib/engine-run.fixture.js';
  import preview from '../../../../../.storybook/preview';
  import EngineRunDetails from './EngineRunDetails.svelte';

  const START = Date.UTC(2026, 6, 4, 12, 32, 5);
  const STOP = START + 250_000;

  const { Story } = preview.meta({
    title: 'Engine run details/EngineRunDetails',
    component: EngineRunDetails,
    args: {
      run: engineRunFixture(START, STOP, {
        startAltitudeMslMeters: 700,
        stopAltitudeMslMeters: 1100,
      }),
      newest: { unixMilliseconds: START + 600_000, altitudeMslMeters: 1800 },
      altitudeUnit: 'm',
    },
    parameters: {
      docs: {
        description: {
          component:
            'The details show the start, the stop, the duration, and the altitude change of an engine run. While the engine runs, a dash replaces the stop, and the other values go up to the newest sample. A dash also replaces the altitude change without an altitude.',
        },
      },
    },
  });
</script>

<Story name="Stopped" />
<Story
  name="Running"
  args={{ run: engineRunFixture(START, null, { startAltitudeMslMeters: 700 }) }}
/>
<Story name="No altitude" args={{ run: engineRunFixture(START, STOP) }} />
