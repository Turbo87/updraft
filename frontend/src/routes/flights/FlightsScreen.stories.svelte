<script module lang="ts">
  import type { ComponentProps } from 'svelte';

  import preview from '../../../.storybook/preview';
  import FlightsScreen from './FlightsScreen.svelte';

  const openLog = { takeoff: Date.UTC(2026, 11, 22, 10, 42) };
  const flights: [string, number, number][] = [
    ['2026-12-22', Date.UTC(2026, 11, 22, 8, 14), 2_040],
    ['2026-12-20', Date.UTC(2026, 11, 20, 9, 52), 7_860],
    ['2026-08-29', Date.UTC(2026, 7, 29, 8, 21), 24_480],
  ];
  const logs = flights.map(([date, takeoff, duration]) => ({
    name: `${date}-XUP-K7M2QX-01.igc`,
    date: Date.parse(date),
    flight: { takeoff, duration },
    signed: false,
  }));
  const damaged = {
    name: '2026-05-23-XUP-K7M2QX-01.igc',
    date: Date.UTC(2026, 4, 23),
    flight: null,
    signed: false,
  };

  /** The oldest flight is from before the first signatures. */
  const androidLogs = logs.map((log, index) => ({ ...log, signed: index < 2 }));

  type Args = ComponentProps<typeof FlightsScreen>;

  const { Story } = preview.meta({
    title: 'Screens/Flights',
    component: FlightsScreen,
    args: {
      status: { openLog, writeFailed: false, missingKey: null },
      logs: [...logs, damaged],
      listFailed: false,
      replaying: false,
      locale: 'en',
      android: false,
      internalGps: null,
      onStop: async () => {},
      onReplay: () => {},
      onShare: async () => {},
      onDelete: async () => {},
    },
    parameters: {
      layout: 'fullscreen',
      docs: {
        description: {
          component:
            'The Flights screen lists the IGC logs, newest flight first. The open log has a card of its own with Stop. On Android, a notice explains why the internal GPS does not run, because no log is possible without it. Also only on Android, a shield marks each signed log, and a line at the top explains why new logs stay unsigned. A finished log has Replay directly in its row and the other actions in a menu. All times are local.',
        },
      },
    },
  });
</script>

{#snippet template(args: Args)}
  <div class="flights-screen-story">
    <FlightsScreen {...args} />
  </div>
{/snippet}

<Story name="In flight" {template} />
<Story
  name="On the ground"
  args={{ status: { openLog: null, writeFailed: false, missingKey: null } }}
  {template}
/>
<Story
  name="Write error"
  args={{ status: { openLog, writeFailed: true, missingKey: null } }}
  {template}
/>
<Story name="Replay" args={{ replaying: true }} {template} />
<Story name="Android" args={{ android: true, logs: androidLogs }} {template} />
<Story
  name="Android without the internal GPS"
  args={{
    status: { openLog: null, writeFailed: false, missingKey: null },
    android: true,
    internalGps: { status: 'locationOff' },
  }}
  {template}
/>
<Story
  name="Android creates a key"
  args={{
    status: { openLog: null, writeFailed: false, missingKey: 'preparing' },
    android: true,
    logs: androidLogs,
  }}
  {template}
/>
<Story
  name="Android without a key"
  args={{
    status: { openLog: null, writeFailed: false, missingKey: 'noInternet' },
    android: true,
    logs: androidLogs,
  }}
  {template}
/>
<Story
  name="Empty"
  args={{ status: { openLog: null, writeFailed: false, missingKey: null }, logs: [] }}
  {template}
/>

<style>
  .flights-screen-story {
    height: 100vh;
  }
</style>
