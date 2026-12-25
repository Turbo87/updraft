<script module lang="ts">
  import { enteredValues } from '#lib/traffic.fixture.js';
  import preview from '../../../../../.storybook/preview';
  import EditTraffic from './EditTraffic.svelte';

  const { Story } = preview.meta({
    title: 'Traffic details/EditTraffic',
    component: EditTraffic,
    parameters: {
      docs: {
        description: {
          component:
            'The row lists the fields that the pilot changed. It opens a form for all data of the aircraft.',
        },
      },
    },
    args: {
      name: 'AB',
      received: { competitionId: { text: 'AB', source: 'ogn' } },
      onSave: async () => {},
    },
  });
</script>

<Story name="Received data" />
<Story
  name="Changed data"
  args={{ entered: enteredValues({ pilot: 'Jane Doe', frequency: '123.505', note: 'Tow pilot' }) }}
/>
<Story name="Disabled" args={{ disabled: true }} />
