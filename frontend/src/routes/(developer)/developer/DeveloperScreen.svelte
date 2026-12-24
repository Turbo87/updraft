<!--
@component
The page for the developer tools. It opens only while developer mode is on, so its switch can only
turn the mode off.
-->
<script lang="ts">
  import { resolve } from '$app/paths';

  import Card from '#lib/Card.svelte';
  import Checkbox from '#lib/Checkbox.svelte';
  import ListRow from '#lib/ListRow.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';

  type Props = {
    onTurnOff: () => Promise<void>;
  };

  let { onTurnOff }: Props = $props();

  let pending = $state(false);
  let failed = $state(false);

  async function turnOff(event: Event & { currentTarget: HTMLInputElement }): Promise<void> {
    // The switch stays on until the setting has changed.
    event.currentTarget.checked = true;
    pending = true;
    failed = false;
    try {
      await onTurnOff();
    } catch {
      failed = true;
    } finally {
      pending = false;
    }
  }
</script>

<ScreenScaffold
  backHref={resolve('/menu')}
  backLabel={m.back_to_main_menu()}
  title={m.developer_heading()}
>
  <div class="cards">
    <Card>
      <label class={{ pending }}>
        {m.developer_mode_switch()}
        <Checkbox checked disabled={pending} onchange={turnOff} />
      </label>
      {#if failed}
        <p role="alert">{m.developer_mode_change_failed()}</p>
      {/if}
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

  label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    min-height: var(--target-min);
    padding: var(--space-2) var(--space-5);
    font: var(--text-row-label);
    cursor: pointer;
  }

  .pending {
    cursor: wait;
  }

  p {
    margin: 0;
    padding: var(--space-3) var(--space-5);
    border-block-start: 1px solid var(--color-separator);
    color: var(--color-error-text);
    font: var(--text-row-detail);
  }
</style>
