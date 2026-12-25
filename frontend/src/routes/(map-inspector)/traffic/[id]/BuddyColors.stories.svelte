<script module lang="ts">
  import type { BuddyColor } from '#lib/protocol/generated/BuddyColor.js';

  import { trafficRecord } from '#lib/traffic.fixture.js';
  import preview from '../../../../../.storybook/preview';
  import BuddyColors from './BuddyColors.svelte';

  const ID = 'DD1234';

  function buddy(buddyColor: BuddyColor) {
    return { [ID]: trafficRecord({ buddyColor }) };
  }

  const { Story } = preview.meta({
    title: 'Traffic details/BuddyColors',
    component: BuddyColors,
    parameters: {
      docs: {
        description: {
          component:
            'A tap on a color marks the aircraft as a buddy, and a tap on the selected color removes the mark. The first color is the current or the last one of the aircraft, and the next ones are the colors of the most buddies. The last button opens a dialog with all colors.',
        },
      },
    },
    args: { radioId: ID, name: 'AB', records: {}, onChange: async () => {} },
  });
</script>

<Story name="Not a buddy" />
<Story name="Buddy" args={{ records: buddy('violet') }} />
<Story name="White buddy" args={{ records: buddy('white') }} />
<Story
  name="Failed change"
  args={{ onChange: () => Promise.reject(new Error('The driver stopped')) }}
/>
