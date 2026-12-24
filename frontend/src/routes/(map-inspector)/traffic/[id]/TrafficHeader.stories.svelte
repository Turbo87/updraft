<script module lang="ts">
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

  const { Story } = preview.meta({
    title: 'Traffic details/TrafficHeader',
    component: TrafficHeader,
    parameters: {
      docs: {
        description: {
          component:
            'The header of the traffic details starts with a plate that shows the competition ID, else the registration, else the symbol of the aircraft type. The first line is the pilot, else the aircraft model, else the aircraft type. The second line has the other names, or the ID of a target without names. While the details are scrolled, the header is compact and shows only the plate and the first line. The back button is absent when the details did not open from the list.',
        },
      },
    },
    args: {
      id: ID,
      target,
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
  args={{
    target: { ...target, identity: { registration: 'D-1234', aircraftModel: 'LS 8' } },
  }}
/>
<Story
  name="Long names"
  args={{
    target: {
      ...target,
      identity: {
        ...identity,
        pilot: 'Maximiliane Musterfrau',
        aircraftModel: 'Duo Discus XLT',
      },
    },
  }}
/>
<Story name="Without names" args={{ target: { ...target, identity: {} } }} />
<Story
  name="Random ID of an unknown aircraft"
  args={{
    id: 'random:ABC123',
    target: trafficTarget('random:ABC123', { trafficType: 'unknown' }),
  }}
/>
<Story name="Not found" args={{ target: undefined, onBack: undefined }} />
