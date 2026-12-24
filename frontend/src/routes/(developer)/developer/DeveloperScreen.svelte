<!--
@component
The page for the developer tools. It opens only while developer mode is on, so its switch can only
turn the mode off.
-->
<script lang="ts">
  import { resolve } from '$app/paths';

  import Card from '#lib/Card.svelte';
  import ListRow from '#lib/ListRow.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import DeveloperSwitch from './DeveloperSwitch.svelte';

  type Props = {
    onTurnOff: () => Promise<void>;
  };

  let { onTurnOff }: Props = $props();
</script>

<ScreenScaffold
  backHref={resolve('/menu')}
  backLabel={m.back_to_main_menu()}
  title={m.developer_heading()}
>
  <div class="cards">
    <Card>
      <DeveloperSwitch
        label={m.developer_mode_switch()}
        checked
        errorMessage={m.developer_mode_change_failed()}
        onChange={onTurnOff}
      />
    </Card>
    <Card>
      <ListRow
        href={resolve('/(developer)/debug-recordings')}
        icon="i-mdi-bug-outline"
        label={m.debug_recordings_heading()}
        size="large"
      />
    </Card>
  </div>
</ScreenScaffold>

<style>
  .cards {
    display: grid;
    gap: var(--space-6);
  }
</style>
