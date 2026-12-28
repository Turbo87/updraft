<script lang="ts">
  import { m } from '#lib/paraglide/messages.js';
  import Card from './Card.svelte';
  import SwitchRow from './SwitchRow.svelte';

  type Props = {
    engineNoise: boolean;
    setEngineNoise: (enabled: boolean) => Promise<void>;
    /** Whether the app can use the microphone, or `null` while this is not known. */
    microphoneAccess: boolean | null;
  };

  let { engineNoise, setEngineNoise, microphoneAccess }: Props = $props();
</script>

<Card>
  <SwitchRow
    label={m.engine_noise_label()}
    description={m.engine_noise_description()}
    checked={engineNoise}
    onChange={setEngineNoise}
  />
  {#if engineNoise && microphoneAccess === false}
    <p role="status">{m.engine_noise_permission_denied()}</p>
  {/if}
</Card>

<style>
  p {
    margin: 0;
    padding: var(--space-3) var(--space-5);
    border-block-start: 1px solid var(--color-separator);
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }
</style>
