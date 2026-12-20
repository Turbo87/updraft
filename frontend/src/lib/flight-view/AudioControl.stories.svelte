<script module lang="ts">
  import type { AudioStatus } from '#lib/client/index.js';

  import preview from '../../../.storybook/preview';
  import AudioControl from './AudioControl.svelte';

  const status: AudioStatus = {
    enabled: true,
    state: 'recording',
    frames: 728 * 48_000,
    bytes: 48_000_000,
    low: false,
  };

  const { Story } = preview.meta({
    title: 'Flight View/AudioControl',
    component: AudioControl,
    args: { status, onStop: async () => {} },
  });
</script>

<Story name="Recording" />
<Story name="Panel" args={{ open: true }} />
<Story name="Low storage" args={{ status: { ...status, low: true } }} />
<Story name="Budget reached" args={{ status: { ...status, state: 'budget' } }} />
<Story name="Permission lost" args={{ status: { ...status, state: 'permission' } }} />
