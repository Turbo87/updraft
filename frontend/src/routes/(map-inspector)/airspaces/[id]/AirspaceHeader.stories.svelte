<script module lang="ts">
  import { AIRSPACE_BROWSER_FIXTURE } from '#lib/map/airspace.fixture.js';
  import preview from '../../../../../.storybook/preview';
  import AirspaceHeader from './AirspaceHeader.svelte';

  const airspace = AIRSPACE_BROWSER_FIXTURE.features[0];

  const { Story } = preview.meta({
    title: 'Airspace details/AirspaceHeader',
    component: AirspaceHeader,
    parameters: {
      docs: {
        description: {
          component:
            'The header of the airspace details shows the name on one line, then the class badge and the type. While the details are scrolled, the header is compact and shows only the name. The back button returns to the list of the map inspector. It is absent when the details did not open from the list.',
        },
      },
    },
    args: {
      airspace,
      locale: 'en',
      compact: false,
      onBack: () => {},
      onClose: () => {},
    },
  });
</script>

<Story name="Opened from the list" />
<Story name="Direct visit" args={{ onBack: undefined }} />
<Story
  name="Unclassified with a long name"
  args={{
    airspace: {
      ...airspace,
      properties: {
        ...airspace.properties,
        name: 'ED-R43A ECKERNFOERDER BUCHT MON-FRI+',
        type: 1,
        icaoClass: 8,
      },
    },
  }}
/>
<Story name="Compact" args={{ compact: true }} />
<Story name="Loading" args={{ airspace: undefined }} />
