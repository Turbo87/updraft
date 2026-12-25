<script module lang="ts">
  import type { TrafficAltitudeSample } from '#lib/map/traffic-trail.js';

  import preview from '../../../../../.storybook/preview';
  import { altitudesFixture } from './altitude.fixture';
  import AltitudeGraph from './AltitudeGraph.svelte';

  const altitudes = altitudesFixture(10);

  /** Removes the altitudes between two times in seconds before the end. */
  function without(from: number, to: number) {
    return ({ milliseconds }: TrafficAltitudeSample) =>
      milliseconds <= -from * 1000 || milliseconds >= -to * 1000;
  }

  /** Moves the altitudes of the last 4 minutes by 60 m, as after a change to another source. */
  function withSourceChange(sample: TrafficAltitudeSample): TrafficAltitudeSample {
    if (sample.milliseconds < -240_000) return sample;
    return { ...sample, altitudeMeters: sample.altitudeMeters + 60, sourceChanges: 1 };
  }

  const { Story } = preview.meta({
    title: 'Traffic details/AltitudeGraph',
    component: AltitudeGraph,
    args: {
      altitudes,
      ownship: altitudesFixture(10, { baseMeters: 850 }),
      end: 0,
      lostSeconds: null,
      colored: true,
      stale: false,
      altitudeUnit: 'm',
      verticalSpeedUnit: 'm/s',
    },
    parameters: {
      docs: {
        description: {
          component:
            'The altitude graph shows the last 2, 5, or 10 minutes of a traffic target. The line has the climb colors. A time without reception and a change of the altitude source are dotted. A label shows the average climb and the gain of each climb, and the loss of each glide. The thin line is the altitude of the ownship. It is hidden when it makes the line of the target too flat. For an old target, the graph ends at the last contact.',
        },
      },
    },
  });
</script>

<Story name="Climb and glides" />
<Story name="Feet" args={{ altitudeUnit: 'ft', verticalSpeedUnit: 'ft/min' }} />
<Story
  name="Without reception"
  args={{ altitudes: altitudes.filter(without(420, 330)).filter(without(90, 40)) }}
/>
<Story name="Other altitude source" args={{ altitudes: altitudes.map(withSourceChange) }} />
<Story
  name="Single altitudes"
  args={{ altitudes: altitudes.filter((_, index) => index % 45 === 0) }}
/>
<Story name="Ownship far below" args={{ ownship: altitudesFixture(10, { baseMeters: 100 }) }} />
<Story name="No climb in thermals" args={{ colored: false }} />
<Story name="Window of 5 minutes" args={{ altitudes: altitudesFixture(4) }} />
<Story name="Window of 2 minutes" args={{ altitudes: altitudesFixture(1) }} />
<Story name="Stale target" args={{ altitudes: altitudesFixture(9), end: 12_000, stale: true }} />
<Story name="Old target" args={{ lostSeconds: 720, stale: true }} />
