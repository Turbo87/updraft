<script module lang="ts">
  import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments.js';
  import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
  import type { TrafficUpdate } from '#lib/protocol/generated/TrafficUpdate.js';
  import type { TrafficSubscriber } from '#lib/stores/traffic.svelte.js';

  import { defineMeta } from '@storybook/sveltekit';
  import { fn } from 'storybook/test';

  import { instrumentsFixture } from '#lib/instruments.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import { InstrumentsStore } from '#lib/stores/instruments.svelte.js';
  import { TrafficStore } from '#lib/stores/traffic.svelte.js';
  import { trafficTarget } from '#lib/traffic.fixture.js';
  import TrafficDetails from '../routes/traffic/[id]/TrafficDetails.svelte';

  const target = trafficTarget('DDX7A2', {
    position: { latitudeDegrees: 50.82902, longitudeDegrees: 6.24417 },
    altitudeMslMeters: 1180,
    climb: { average20s: 2.1, average30s: 0, normalizedEma: -0.5, smoothed20s: 1.5 },
    trackDegrees: 241,
  });

  const identifiedTarget = {
    ...target,
    id: 'ABC123',
    flarmnet: {
      flarmId: 'ABC123',
      callSign: 'EL',
      registration: 'D-TEST',
      planeType: 'AS 33',
      pilotName: 'Example Pilot',
      airfield: 'Example Airfield',
      frequency: '123.450',
    },
  } satisfies PublishedTrafficTarget;

  const ownship = {
    position: { latitudeDegrees: 50.806, longitudeDegrees: 6.19 },
    altitudeMeters: 1115,
    groundSpeedMetersPerSecond: 31,
    trackDegrees: 225,
    turnRateDegreesPerSecond: null,
    fixTime: null,
    stale: false,
  } satisfies GpsInstruments;

  function createInstrumentsStore(gps: GpsInstruments | null): InstrumentsStore {
    let instruments = new InstrumentsStore();
    instruments.apply({
      topic: 'instruments',
      value: instrumentsFixture({ gps }),
    });
    return instruments;
  }

  function createTrafficStore(value: PublishedTrafficTarget | null): TrafficStore {
    let traffic = new TrafficStore();
    traffic.apply({
      topic: 'traffic',
      value: { type: 'snapshot', value: value ? [value] : [] },
    });
    return traffic;
  }

  class UnavailableTrafficStore extends TrafficStore {
    constructor(value: PublishedTrafficTarget) {
      super();
      this.apply({ topic: 'traffic', value: { type: 'snapshot', value: [value] } });
    }

    override subscribe(subscriber: TrafficSubscriber): () => void {
      let update: TrafficUpdate = {
        type: 'delta',
        value: { upserts: [], removed: [target.id] },
      };
      subscriber(update, new Map());
      return () => {};
    }
  }

  const instruments = createInstrumentsStore(ownship);

  const { Story } = defineMeta({
    title: 'Screens/Traffic details',
    component: TrafficDetails,
    args: {
      backLabel: 'Back',
      id: target.id,
      instruments,
      locale: 'en',
      onBack: fn(),
      traffic: createTrafficStore(target),
      units: metricUnits,
    },
    parameters: {
      layout: 'fullscreen',
      docs: {
        description: {
          component:
            'Traffic details show the latest target report and its relation to ownship. A stale report keeps its last values. A target that disappears from the live traffic set remains visible as unavailable. Distance and bearing stay visible as unavailable until ownship has a position.',
        },
      },
    },
  });
</script>

<Story name="Fresh target" />

<Story
  name="Stale target"
  args={{
    traffic: createTrafficStore({
      ...target,
      altitudeMslMeters: null,
      trackDegrees: null,
      stale: true,
    }),
  }}
/>

<Story
  name="OGN target"
  args={{
    traffic: createTrafficStore({
      ...target,
      source: 'ogn',
      ognName: 'AB',
      positionAgeSeconds: 4,
    }),
  }}
/>

<Story name="Unavailable target" args={{ traffic: new UnavailableTrafficStore(target) }} />

<Story name="No ownship position" args={{ instruments: createInstrumentsStore(null) }} />

<Story name="Not found" args={{ traffic: createTrafficStore(null) }} />

<Story
  name="FlarmNet record"
  args={{ id: identifiedTarget.id, traffic: createTrafficStore(identifiedTarget) }}
/>

<Story
  name="Partial FlarmNet record"
  args={{
    id: identifiedTarget.id,
    traffic: createTrafficStore({
      ...identifiedTarget,
      flarmnet: {
        ...identifiedTarget.flarmnet,
        callSign: '',
        pilotName: '',
        airfield: '',
        frequency: '',
      },
    }),
  }}
/>
