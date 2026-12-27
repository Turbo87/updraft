<script module lang="ts">
  import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';

  import { TrafficStore } from '#lib/stores/traffic.svelte.js';
  import { trafficTarget } from '#lib/traffic.fixture.js';
  import preview from '../../../../../.storybook/preview';
  import TrafficHeader from './TrafficHeader.svelte';

  const ID = 'DD1234';
  const identity = {
    competitionId: 'AB',
    registration: 'D-1234',
    pilot: 'Jane Doe',
    aircraftModel: 'LS 8',
  };
  const target = trafficTarget(ID, { identity });

  function createStore(...targets: PublishedTrafficTarget[]): TrafficStore {
    let traffic = new TrafficStore();
    traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: targets } });
    return traffic;
  }

  function targetArgs(target: PublishedTrafficTarget) {
    return { id: target.id, target, traffic: createStore(target) };
  }

  /** Returns a store after a seek in a replay to a time without `target`. */
  function createStoreAfterSeek(target: PublishedTrafficTarget): TrafficStore {
    let traffic = createStore(target);
    traffic.clearHistory();
    traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [] } });
    return traffic;
  }

  const { Story } = preview.meta({
    title: 'Traffic details/TrafficHeader',
    component: TrafficHeader,
    parameters: {
      docs: {
        description: {
          component:
            'The header of the traffic details starts with a plate that shows the competition ID, else the registration, else the symbol of the aircraft type. The first line is the pilot, else the aircraft model, else the aircraft type. The second line has the other names, or the ID of a target without names. Behind them is an icon for the receiver. A WeGlide Live target also shows the age of its position. A stale or unavailable target has a crossed-out icon with the age in the caution color. After a seek in a replay to a time without the target, the icon has no age. With a FLARM warning, the plate has the color of the symbol on the map: amber, orange, or red. While the details are scrolled, the header is compact and shows only the plate and the first line. The back button is absent when the details did not open from the list.',
        },
      },
    },
    args: {
      ...targetArgs(target),
      locale: 'en',
      compact: false,
      onBack: () => {},
      onClose: () => {},
    },
  });
</script>

<Story name="All names" />
<Story name="Compact" args={{ compact: true }} />
<Story
  name="Without a competition ID"
  args={targetArgs({
    ...target,
    identity: { registration: 'D-1234', aircraftModel: 'LS 8' },
  })}
/>
<Story
  name="Long names"
  args={targetArgs({
    ...target,
    identity: { ...identity, pilot: 'Maximiliane Musterfrau', aircraftModel: 'Duo Discus XLT' },
  })}
/>
<Story name="Without names" args={targetArgs({ ...target, identity: {} })} />
<Story
  name="Random ID of an unknown aircraft"
  args={targetArgs(trafficTarget('random:ABC123', { trafficType: 'unknown' }))}
/>
<Story
  name="WeGlide Live target"
  args={targetArgs({ ...target, source: 'ogn', positionAgeSeconds: 14 })}
/>
<Story name="Stale target" args={targetArgs({ ...target, stale: true, positionAgeSeconds: 12 })} />
<Story
  name="Old WeGlide Live target"
  args={targetArgs({ ...target, source: 'ogn', stale: true, old: true, positionAgeSeconds: 720 })}
/>
<Story name="Unavailable after a seek" args={{ traffic: createStoreAfterSeek(target) }} />
<Story name="Low warning" args={targetArgs({ ...target, alarmLevel: 'low' })} />
<Story name="Important warning" args={targetArgs({ ...target, alarmLevel: 'important' })} />
<Story name="Urgent warning" args={targetArgs({ ...target, alarmLevel: 'urgent' })} />
<Story
  name="Warning without names"
  args={targetArgs({ ...target, identity: {}, alarmLevel: 'low' })}
/>
<Story
  name="Compact with a warning"
  args={{ ...targetArgs({ ...target, alarmLevel: 'urgent' }), compact: true }}
/>
<Story name="Unavailable target" args={{ traffic: createStore() }} />
<Story name="Not found" args={{ target: undefined, traffic: createStore(), onBack: undefined }} />
