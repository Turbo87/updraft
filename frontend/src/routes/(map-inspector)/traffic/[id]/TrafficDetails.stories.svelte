<script module lang="ts">
  import type { WeglideGlider } from '#lib/client/index.js';
  import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
  import type { TrafficSubscriber } from '#lib/stores/traffic.svelte.js';

  import { FakeClient } from '#lib/client/fake.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import { TrafficStore } from '#lib/stores/traffic.svelte.js';
  import { enteredValues, trafficTarget } from '#lib/traffic.fixture.js';
  import { weglideFlight, weglideGlider, weglidePilot } from '#lib/weglide.fixture.js';
  import preview from '../../../../../.storybook/preview';
  import { altitudesFixture } from './altitude.fixture';
  import TrafficDetails from './TrafficDetails.svelte';

  const target = trafficTarget('DD1234', {
    identity: { frequency: '123.450' },
    altitudeMslMeters: 1350,
    climb: { average20s: 2.1, average30s: 0, normalizedEma: -0.5, smoothed20s: 1.5 },
    groundSpeedMetersPerSecond: 30,
  });

  function createTrafficStore(...targets: PublishedTrafficTarget[]): TrafficStore {
    let traffic = new TrafficStore();
    traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: targets } });
    return traffic;
  }

  function createClient(terrainElevationMeters: number | null): FakeClient {
    let client = new FakeClient();
    client.setPositionInspection({ terrainElevationMeters, glide: null });
    return client;
  }

  function targetArgs(target: PublishedTrafficTarget) {
    return { id: target.id, traffic: createTrafficStore(target) };
  }

  /** Returns a store that received `target` for 10 minutes. */
  function createFlightStore(): TrafficStore {
    let end = target.positionTimeMilliseconds;
    let targets = altitudesFixture(10, { end }).map(({ milliseconds, altitudeMeters }) => ({
      ...target,
      altitudeMslMeters: altitudeMeters,
      positionTimeMilliseconds: milliseconds,
    }));
    let traffic = new TrafficStore();
    for (let target of targets) {
      traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
    }
    return traffic;
  }

  function weglideArgs(glider: WeglideGlider | null, loading = false) {
    let weglide = { glider, picture: glider?.pilot?.picture ?? null, loading, flightTrack: null };
    return { traffic: createFlightStore(), weglide };
  }

  /** Loses its target as soon as the details subscribe. */
  class UnavailableTrafficStore extends TrafficStore {
    constructor(value: PublishedTrafficTarget) {
      super();
      this.apply({ topic: 'traffic', value: { type: 'snapshot', value: [value] } });
    }

    override subscribe(subscriber: TrafficSubscriber): () => void {
      let unsubscribe = super.subscribe(subscriber);
      let value = { upserts: [], removed: [target.id] };
      this.apply({ topic: 'traffic', value: { type: 'delta', value } });
      return unsubscribe;
    }
  }

  /** Seeks to a time without its target as soon as the details subscribe. */
  class SeekTrafficStore extends UnavailableTrafficStore {
    override subscribe(subscriber: TrafficSubscriber): () => void {
      let unsubscribe = super.subscribe(subscriber);
      this.clearHistory();
      return unsubscribe;
    }
  }

  const { Story } = preview.meta({
    title: 'Traffic details/TrafficDetails',
    component: TrafficDetails,
    args: {
      ...targetArgs(target),
      client: createClient(270),
      units: metricUnits,
      climbAverageMethod: 'average20s',
      buddy: { radioId: 'DD1234', records: {}, onChange: async () => {} },
      entered: { values: undefined, onSave: async () => {} },
      ownAircraft: { marked: false, onChange: async () => {} },
    },
    parameters: {
      docs: {
        description: {
          component:
            'The traffic details show the altitude of the last 10 minutes, the flight of today from WeGlide, the buddy colors, the note, the frequency, the values, the link to WeGlide, the edit row, the receiver, the ID, and the switch for the own aircraft. Placeholders keep the space of the data from WeGlide while it loads. Without a flight, the graph also uses the space of the flight. Without a link, the parts below it move up. An unknown value has no cell. A stale or unavailable target has no climb and no ground speed, and its other values have the stale color. When the position is 60 seconds old, the labels say that the values are the last ones. After a seek in a replay to a time without the target, only the buddy colors, the note, the frequency, the disabled edit row, the receiver, the ID, and the switch show.',
        },
      },
    },
  });
</script>

<Story name="All data" args={{ traffic: createFlightStore() }} />
<Story name="WeGlide flight and pilot" args={weglideArgs(weglideGlider())} />
<Story
  name="WeGlide pilot without a picture"
  args={weglideArgs(
    weglideGlider({
      flight: weglideFlight({ airfield: 'Agathazeller Moos/Sonthofen' }),
      pilot: weglidePilot({ name: 'Maximilian Lindner-Brandt', picture: null }),
    }),
  )}
/>
<Story
  name="WeGlide flight without a pilot and a distance"
  args={weglideArgs({
    flight: weglideFlight({ distanceMeters: 0, averageSpeedMetersPerSecond: 0 }),
    pilot: null,
  })}
/>
<Story name="WeGlide data loading" args={weglideArgs(null, true)} />
<Story name="Without data from WeGlide" args={weglideArgs(null)} />
<Story name="Without altitude history" />
<Story
  name="Without data"
  args={targetArgs({
    ...target,
    identity: {},
    altitudeMslMeters: null,
    climb: undefined,
    groundSpeedMetersPerSecond: null,
  })}
/>
<Story name="Sinking" args={{ climbAverageMethod: 'normalizedEma' }} />
<Story name="Without terrain data" args={{ client: createClient(null) }} />
<Story name="Below the terrain" args={{ client: createClient(1380) }} />
<Story
  name="WeGlide Live target"
  args={targetArgs({
    ...target,
    source: 'ogn',
    groundSpeedMetersPerSecond: null,
    positionAgeSeconds: 14,
  })}
/>
<Story name="Stale target" args={targetArgs({ ...target, stale: true, positionAgeSeconds: 12 })} />
<Story
  name="Old target"
  args={targetArgs({ ...target, stale: true, old: true, positionAgeSeconds: 720 })}
/>
<Story name="Unavailable target" args={{ traffic: new UnavailableTrafficStore(target) }} />
<Story name="Unavailable after a seek" args={{ traffic: new SeekTrafficStore(target) }} />
<Story
  name="Note"
  args={{ entered: { values: enteredValues({ note: 'Tow pilot' }), onSave: async () => {} } }}
/>
<Story name="Own aircraft" args={{ ownAircraft: { marked: true, onChange: async () => {} } }} />
<Story
  name="Random ID"
  args={{
    ...targetArgs({ ...target, id: 'random:ABC123' }),
    buddy: undefined,
    entered: undefined,
    ownAircraft: undefined,
  }}
/>
<Story name="Not found" args={{ traffic: createTrafficStore() }} />
