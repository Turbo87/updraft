<script module lang="ts">
  import preview from '../../../../.storybook/preview';
  import DeveloperScreen from './DeveloperScreen.svelte';

  const { Story } = preview.meta({
    title: 'Screens/Developer',
    component: DeveloperScreen,
    parameters: { layout: 'fullscreen' },
    args: { onTurnOff: async () => {} },
  });
</script>

<Story name="Developer mode on" />
