<script module lang="ts">
  import { enteredValues } from '#lib/traffic.fixture.js';
  import preview from '../../../../../.storybook/preview';
  import EditTrafficForm from './EditTrafficForm.svelte';

  const { Story } = preview.meta({
    title: 'Traffic details/EditTrafficForm',
    component: EditTrafficForm,
    parameters: {
      docs: {
        description: {
          component:
            'A field with a changed value shows the received value and its source. An empty field shows the received value as a placeholder.',
        },
      },
    },
    args: {
      received: {
        competitionId: { text: 'AB', source: 'ogn' },
        registration: { text: 'D-1234', source: 'database' },
        aircraftModel: { text: 'LS 8', source: 'broadcast' },
      },
      onSave: async () => {},
    },
  });
</script>

<Story name="Received data" />
<Story
  name="Changed data"
  args={{
    entered: enteredValues({
      competitionId: 'XY',
      registration: 'D-5678',
      pilot: 'Jane Doe',
      aircraftModel: 'LS 8 neo',
      frequency: '123.505',
      note: 'Tow pilot',
    }),
  }}
/>
<Story name="Without received data" args={{ received: {} }} />
