<script module lang="ts">
  import { INFOBOX_INSTRUMENTS } from '#lib/flight-view/infobox/instruments.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import { TrafficStore } from '#lib/stores/traffic.svelte.js';
  import { trafficTarget } from '#lib/traffic.fixture.js';
  import preview from '../../../../../../.storybook/preview';
  import TrafficRow from './TrafficRow.svelte';

  const ID = 'DD1234';
  const target = trafficTarget(ID, {
    altitudeMslMeters: 1480,
    trafficType: 'towPlane',
    identity: {
      competitionId: 'TOW',
      registration: 'D-EFGH',
      pilot: 'Jane Doe',
      aircraftModel: 'Robin DR400',
    },
  });

  /** Returns a store after a seek in a replay to a time without the target. */
  function createStoreAfterSeek(): TrafficStore {
    let traffic = new TrafficStore();
    traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
    traffic.clearHistory();
    return traffic;
  }

  const { Story } = preview.meta({
    title: 'Map inspector/TrafficRow',
    component: TrafficRow,
    parameters: {
      docs: {
        description: {
          component:
            'A traffic row starts with the symbol of the aircraft type, which shows the direction of flight and the color of a FLARM warning. A buddy has a ring in its color around the symbol. The first line has the competition ID, else the registration, and then the pilot, else the aircraft model, else the aircraft type. The second line has the other names, or the ID of a target without names. Behind them is an icon for the receiver. A WeGlide Live target also shows the age of its position. Traffic that can climb in thermals shows its average climb on the right, with the method of the climb average setting, above the altitude relative to the ownship. The climb has the same color as in the map labels, also for a target with a warning. Other traffic shows the relative altitude above the MSL altitude. A stale or unavailable target is grey and shows no warning. It has a crossed-out icon with the age in the caution color. From an age of 60 seconds, the icon and the age are on the right instead of the climb and the altitude. After a seek in a replay to a time without the target, the row has no age, no altitude, and no direction. The row links to the traffic details.',
        },
      },
    },
    args: {
      traffic: { id: ID, target, available: true },
      trafficStore: new TrafficStore(),
      ownship: INFOBOX_INSTRUMENTS.gps,
      units: metricUnits,
      climbAverageMethod: 'smoothed20s',
      locale: 'en',
    },
  });
</script>

<Story name="Available" />
<Story name="Buddy" args={{ buddyColor: 'yellow' }} />
<Story
  name="Stale buddy"
  args={{ buddyColor: 'blue', traffic: { id: ID, target, available: false } }}
/>
<Story
  name="Climbing glider"
  args={{
    traffic: {
      id: ID,
      target: trafficTarget(ID, {
        altitudeMslMeters: 1620,
        identity: { competitionId: 'LS8', registration: 'D-1234', aircraftModel: 'LS 8' },
        climb: { average20s: 1.8, average30s: 1.6, normalizedEma: 1.7, smoothed20s: 2.1 },
      }),
      available: true,
    },
  }}
/>
<Story
  name="Sinking glider"
  args={{
    traffic: {
      id: ID,
      target: trafficTarget(ID, {
        altitudeMslMeters: 980,
        climb: { average20s: -0.9, average30s: -1, normalizedEma: -0.9, smoothed20s: -1.2 },
      }),
      available: true,
    },
  }}
/>
<Story
  name="Without names"
  args={{
    traffic: { id: ID, target: trafficTarget(ID, { altitudeMslMeters: 900 }), available: true },
  }}
/>
<Story
  name="Stale"
  args={{
    traffic: {
      id: ID,
      target: { ...target, stale: true, positionAgeSeconds: 20 },
      available: true,
    },
  }}
/>

<Story
  name="Old"
  args={{
    traffic: {
      id: ID,
      target: { ...target, stale: true, old: true, positionAgeSeconds: 750 },
      available: true,
    },
  }}
/>
<Story
  name="WeGlide Live target"
  args={{
    traffic: {
      id: ID,
      target: { ...target, source: 'ogn', positionAgeSeconds: 14 },
      available: true,
    },
  }}
/>
<Story
  name="Without a competition ID"
  args={{
    traffic: {
      id: ID,
      target: { ...target, identity: { registration: 'D-EFGH', aircraftModel: 'Robin DR400' } },
      available: true,
    },
  }}
/>
<Story
  name="Long names"
  args={{
    traffic: {
      id: ID,
      target: {
        ...target,
        identity: {
          competitionId: 'MM7',
          registration: 'D-KMMM',
          pilot: 'Maximiliane Musterfrau',
          aircraftModel: 'Duo Discus XLT',
        },
      },
      available: true,
    },
  }}
/>
<Story
  name="Random ID of an unknown aircraft"
  args={{
    traffic: {
      id: 'random:ABC123',
      target: trafficTarget('random:ABC123', { trafficType: 'unknown' }),
      available: true,
    },
  }}
/>
<Story
  name="Warning"
  args={{ traffic: { id: ID, target: { ...target, alarmLevel: 'important' }, available: true } }}
/>
<Story name="Unavailable" args={{ traffic: { id: ID, target, available: false } }} />
<Story
  name="Unavailable after a seek"
  args={{ traffic: { id: ID, target, available: false }, trafficStore: createStoreAfterSeek() }}
/>
