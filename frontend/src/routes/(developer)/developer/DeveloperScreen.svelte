<!--
@component
The page for the developer tools. It opens only while developer mode is on.
-->
<script lang="ts">
  import type { OgnStatus } from '#lib/client/index.js';
  import type { ChangeSetting } from '#lib/protocol/generated/ChangeSetting.js';
  import type { Settings } from '#lib/protocol/generated/Settings.js';

  import { resolve } from '$app/paths';

  import Button from '#lib/Button.svelte';
  import Card from '#lib/Card.svelte';
  import ListRow from '#lib/ListRow.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import SwitchRow from '#lib/SwitchRow.svelte';
  import OgnRequests from './OgnRequests.svelte';

  type Props = {
    settings: Settings;
    /** The status of the WeGlide Live requests, or `null` until the app has reported it. */
    ognStatus: OgnStatus | null;
    /** Whether the page shows the button that turns off developer mode. */
    canDisable: boolean;
    changeSetting: (change: ChangeSetting) => Promise<void>;
  };

  type MapOption = {
    type: Extract<ChangeSetting, { enabled: boolean }>['type'];
    label: string;
    warning?: string;
  };

  let { settings, ognStatus, canDisable, changeSetting }: Props = $props();

  let disabling = $state(false);
  let disableFailed = $state(false);

  const mapOptions = $derived<MapOption[]>([
    { type: 'tileBoundaries', label: m.tile_boundaries_switch() },
    { type: 'hitAreas', label: m.hit_areas_switch() },
    { type: 'collisionBoxes', label: m.collision_boxes_switch() },
    { type: 'mapPadding', label: m.map_padding_switch() },
    { type: 'overdraw', label: m.overdraw_switch(), warning: m.overdraw_warning() },
    {
      type: 'continuousRedraw',
      label: m.continuous_redraw_switch(),
      warning: m.continuous_redraw_warning(),
    },
  ]);

  async function disable(): Promise<void> {
    disabling = true;
    disableFailed = false;
    try {
      await changeSetting({ type: 'developerMode', enabled: false });
    } catch {
      disableFailed = true;
    } finally {
      disabling = false;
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
      <ul>
        <li>
          <ListRow
            href={resolve('/(developer)/log-files')}
            icon="i-mdi-text-box-outline"
            label={m.log_files_heading()}
            size="large"
          />
        </li>
        <li>
          <ListRow
            href={resolve('/(developer)/debug-recordings')}
            icon="i-mdi-bug-outline"
            label={m.debug_recordings_heading()}
            size="large"
          />
        </li>
      </ul>
    </Card>
    <Card>
      <SwitchRow
        label={m.debug_panel_switch()}
        checked={settings.debugPanel}
        onChange={(enabled) => changeSetting({ type: 'debugPanel', enabled })}
      />
    </Card>
    <section aria-labelledby="map-options">
      <h2 id="map-options">{m.map_options_heading()}</h2>
      <Card>
        <ul>
          {#each mapOptions as { type, label, warning } (type)}
            <li>
              <SwitchRow
                {label}
                description={warning}
                checked={settings[type]}
                onChange={(enabled) => changeSetting({ type, enabled })}
              />
            </li>
          {/each}
        </ul>
      </Card>
    </section>
    {#if ognStatus}
      <section aria-labelledby="ogn-requests">
        <h2 id="ogn-requests">{m.ogn_traffic_label()}</h2>
        <OgnRequests status={ognStatus} />
      </section>
    {/if}
    {#if canDisable}
      <div>
        <Button
          size="large"
          style="width: 100%"
          variant="secondary"
          loading={disabling}
          onclick={disable}
        >
          {m.developer_mode_disable()}
        </Button>
        {#if disableFailed}<p role="alert">{m.developer_mode_change_failed()}</p>{/if}
      </div>
    {/if}
  </div>
</ScreenScaffold>

<style>
  .cards {
    display: grid;
    gap: var(--space-6);
  }

  h2 {
    margin: 0 0 var(--space-2);
    padding-inline: var(--space-1);
    color: var(--color-text-muted);
    font: var(--text-section-title);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  p {
    margin: var(--space-2) 0 0;
    padding-inline: var(--space-1);
    color: var(--color-error-text);
    font: var(--text-row-detail);
  }

  li + li {
    border-block-start: 1px solid var(--color-separator);
  }
</style>
