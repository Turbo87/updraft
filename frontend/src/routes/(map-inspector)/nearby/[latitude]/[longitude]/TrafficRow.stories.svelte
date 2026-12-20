<script module lang="ts">
  import { INFOBOX_INSTRUMENTS } from '#lib/flight-view/infobox/instruments.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import { trafficTarget } from '#lib/traffic.fixture.js';
  import preview from '../../../../../../.storybook/preview';
  import TrafficRow from './TrafficRow.svelte';

  const ID = 'DD1234';
  const target = trafficTarget(ID, {
    altitudeMslMeters: 1480,
    trafficType: 'towPlane',
    broadcastIdentity: { callsign: 'TOW', registration: 'D-EFGH', pilotName: 'Jane Doe' },
    flarmnet: {
      flarmId: 'DD1234',
      callSign: '',
      registration: '',
      planeType: 'Robin DR400',
      pilotName: '',
      airfield: '',
      frequency: '',
    },
  });

  const { Story } = preview.meta({
    title: 'Map inspector/TrafficRow',
    component: TrafficRow,
    parameters: {
      docs: {
        description: {
          component:
            'A traffic row shows the callsign and the registration, then the pilot and the aircraft model. Traffic that can climb in thermals shows its average climb on the right, with the method of the climb average setting, above the altitude relative to the ownship. The climb has the same color as in the map labels, also for a target with a warning. Other traffic shows the relative altitude above the MSL altitude. Without an aircraft model, the row shows the traffic type. A stale or unavailable target is grey. The row links to the traffic details.',
        },
      },
    },
    args: {
      traffic: { id: ID, target, available: true },
      ownship: INFOBOX_INSTRUMENTS.gps,
      units: metricUnits,
      climbAverageMethod: 'smoothed20s',
      locale: 'en',
    },
  });
</script>

<Story name="Available" />
<Story
  name="Climbing glider"
  args={{
    traffic: {
      id: ID,
      target: trafficTarget(ID, {
        altitudeMslMeters: 1620,
        broadcastIdentity: { callsign: 'LS8', registration: 'D-1234', aircraftType: 'LS 8' },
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
  name="Without identity"
  args={{
    traffic: { id: ID, target: trafficTarget(ID, { altitudeMslMeters: 900 }), available: true },
  }}
/>
<Story
  name="Stale"
  args={{ traffic: { id: ID, target: { ...target, stale: true }, available: true } }}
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
<Story name="Unavailable" args={{ traffic: { id: ID, target, available: false } }} />
<Story
  name="Unavailable without data"
  args={{ traffic: { id: ID, target: null, available: false } }}
/>
