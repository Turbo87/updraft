<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import AirspaceClassBadge from './AirspaceClassBadge.svelte';

  const { Story } = defineMeta({
    title: 'Components/AirspaceClassBadge',
    component: AirspaceClassBadge,
    parameters: {
      layout: 'centered',
      docs: {
        description: {
          component:
            'Use an airspace class badge to show the ICAO class of an airspace before its type. The badge shows only the class letter. Screen readers announce the full class name. An unclassified airspace shows no badge. The badge size follows the font size of the surrounding text. To align the badge with the text, put both in a flex row with `align-items: center` and trim the text with `text-box: trim-both cap alphabetic`.',
        },
      },
    },
    args: { icaoClass: 3, locale: 'en' },
  });
</script>

<Story name="Class D" />
