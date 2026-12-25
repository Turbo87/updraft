<script lang="ts">
  import { resolve } from '$app/paths';

  import Button from './Button.svelte';
  import Card from './Card.svelte';
  import ListRow from './ListRow.svelte';
  import { m } from './paraglide/messages.js';
  import ScreenScaffold from './ScreenScaffold.svelte';

  /** A formatted number with its unit. */
  type DisplayValue = { value: string; unit: string };

  type Props = {
    /** The active aircraft. The summary is its type with the active configuration. */
    aircraft?: { registration: string; summary: string };
    /** The name of the active pilot. */
    pilot?: string;
    macCready: DisplayValue;
    /** The bugs in percent. */
    bugs: number;
    /** The water in all tanks, or `null` to hide it. */
    water: DisplayValue | null;
    onOpenPerformance: () => void;
    /** The QNH in hPa. */
    qnh: number;
    onOpenQnh: () => void;
    onOpenTask: () => void;
    onOpenWeather: () => void;
    buildDate?: string;
    /** The file name of the shown replay. */
    replayFile?: string;
    onOpenReplay: () => void;
    /** Without it, the menu does not offer a new flight. */
    onNewFlight?: () => void;
    /** The takeoff mass is above the maximum takeoff mass. */
    tooHeavy?: boolean;
    /** Shows the row of the Developer page. */
    developerMode?: boolean;
    onQuit?: () => void;
  };

  let {
    aircraft,
    pilot,
    macCready,
    bugs,
    water,
    onOpenPerformance,
    qnh,
    onOpenQnh,
    onOpenTask,
    onOpenWeather,
    buildDate,
    replayFile,
    onOpenReplay,
    onNewFlight,
    tooHeavy = false,
    developerMode = false,
    onQuit,
  }: Props = $props();

  function openPerformance(event: MouseEvent): void {
    event.preventDefault();
    onOpenPerformance();
  }

  function openReplay(event: MouseEvent): void {
    event.preventDefault();
    onOpenReplay();
  }

  function openTask(event: MouseEvent): void {
    event.preventDefault();
    onOpenTask();
  }

  function openWeather(event: MouseEvent): void {
    event.preventDefault();
    onOpenWeather();
  }

  function openQnh(event: MouseEvent): void {
    event.preventDefault();
    onOpenQnh();
  }
</script>

{#snippet flightValue(name: string, { value, unit }: DisplayValue)}
  <a href={resolve('/(control-sheet)/performance')} onclick={openPerformance}>
    <span class="name">{name}</span>
    <span class="value"><strong>{value}</strong> <small>{unit}</small></span>
  </a>
{/snippet}

{#snippet caution(text: string)}<strong class="caution">{text}</strong>{/snippet}

<ScreenScaffold
  backHref={resolve('/')}
  backLabel={m.back_to_flight_view()}
  title={m.main_menu_heading()}
>
  <nav aria-label={m.main_menu_heading()}>
    <Card>
      <div class="group">
        <div class="values">
          {@render flightValue('MC', macCready)}
          {@render flightValue(m.bugs_label(), { value: bugs.toFixed(0), unit: '%' })}
          {#if water}{@render flightValue(m.water_label(), water)}{/if}
        </div>
        <ListRow
          href={resolve('/(control-sheet)/qnh')}
          icon="i-mdi-gauge"
          label="QNH"
          size="large"
          value={`${qnh} hPa`}
          onclick={openQnh}
        />
      </div>
    </Card>
    <Card>
      <div class="group">
        <ListRow
          href={resolve('/navigation')}
          icon="i-mdi-navigation"
          label={m.navigation_heading()}
          size="large"
        />
        <ListRow
          href={resolve('/task')}
          icon="i-mdi-map-marker-path"
          label={m.task_heading()}
          size="large"
          onclick={openTask}
        />
        <ListRow
          href={resolve('/weather')}
          icon="i-mdi-weather-partly-cloudy"
          label={m.weather_heading()}
          size="large"
          disabled={replayFile !== undefined}
          onclick={openWeather}
        />
        <ListRow
          href={resolve('/flight-setup')}
          icon="i-mdi-tune-variant"
          label={m.flight_setup_heading()}
          size="large"
          {...tooHeavy && { detail: m.takeoff_mass_too_high(), formatDetail: caution }}
        />
        <ListRow
          href={resolve('/aircraft')}
          icon="i-mdi-airplane"
          label={aircraft?.registration ?? m.aircraft_heading()}
          detail={aircraft?.summary}
          size="large"
        />
        <ListRow
          href={resolve('/menu')}
          icon="i-updraft-replay"
          label={m.replay()}
          detail={replayFile}
          size="large"
          onclick={openReplay}
        />
        <ListRow
          href={resolve('/flights')}
          icon="i-mdi-airplane-clock"
          label={m.flights_heading()}
          size="large"
        />
      </div>
    </Card>
    <Card>
      <div class="group">
        <ListRow
          href={resolve('/pilot')}
          icon="i-mdi-account-circle-outline"
          label={m.pilot_heading()}
          size="large"
          value={pilot ?? ''}
        />
        <ListRow
          href={resolve('/settings')}
          icon="i-mdi-cog-outline"
          label={m.settings_heading()}
          size="large"
        />
        {#if developerMode}
          <ListRow
            href={resolve('/(developer)/developer')}
            icon="i-mdi-code-tags"
            label={m.developer_heading()}
            size="large"
          />
        {/if}
        <ListRow
          href={resolve('/about')}
          icon="i-mdi-information-outline"
          label={m.about_heading()}
          size="large"
          value={buildDate ?? '—'}
        />
      </div>
    </Card>
  </nav>
  {#if onNewFlight}
    <section class="action">
      <p>{m.new_flight_hint()}</p>
      <Button size="large" style="width: 100%" variant="destructive-outline" onclick={onNewFlight}>
        <span aria-hidden="true" class="i-mdi-restart action-icon"></span>
        {m.new_flight()}
      </Button>
    </section>
  {/if}
  {#if onQuit}
    <section class="action">
      <p>{m.quit_app_hint()}</p>
      <Button size="large" style="width: 100%" variant="destructive-outline" onclick={onQuit}>
        <span aria-hidden="true" class="i-mdi-power action-icon"></span>
        {m.quit_app()}
      </Button>
    </section>
  {/if}
</ScreenScaffold>

<style>
  nav {
    display: grid;
    gap: var(--space-6);
  }

  .group > :global(.list-row) {
    border-radius: 0;
  }

  .group > :global(* + .list-row) {
    border-block-start: 1px solid var(--color-separator);
  }

  .values {
    display: grid;
    grid-auto-columns: minmax(0, 1fr);
    grid-auto-flow: column;
  }

  .values a {
    display: grid;
    gap: 0.125rem;
    align-content: center;
    min-height: 4.25rem;
    padding: var(--space-2) var(--space-3) var(--space-2) var(--space-5);
    color: var(--color-text);
    text-decoration: none;
  }

  .values a + a {
    border-inline-start: 1px solid var(--color-separator);
  }

  .values a:active {
    background: var(--color-control-surface-pressed);
  }

  .values a:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  .name {
    color: var(--color-text-muted);
    font: 600 1rem / 1.25 var(--font-ui);
  }

  /* A long unit wraps below the value. */
  .value {
    font: var(--text-value-sm);
    font-variant-numeric: tabular-nums;
  }

  .value small {
    color: var(--color-text-muted);
    font: 600 1rem / 1 var(--font-numeric);
    white-space: nowrap;
  }

  .caution {
    color: var(--color-caution-text);
    font-weight: 600;
  }

  .action {
    margin-block-start: var(--space-8);
  }

  .action p {
    margin: 0 0 var(--space-3);
    color: var(--color-text-muted);
    font: var(--text-body);
  }

  .action-icon {
    font-size: 1.25rem;
  }
</style>
