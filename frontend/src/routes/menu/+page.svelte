<script lang="ts">
  import { afterNavigate } from '$app/navigation';

  import { aircraftRegistration } from '#lib/aircraft-label.js';
  import { getAppContext } from '#lib/app-context.js';
  import ConfirmDialog from '#lib/ConfirmDialog.svelte';
  import { openControlSheet, recordMapOrigin, taskRoute } from '#lib/control-sheet-history.js';
  import MainMenuScreen from '#lib/MainMenuScreen.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { formatDisplayQuantity, macCreadyQuantity } from '#lib/quantity.js';
  import { formatTankVolume } from '#lib/tank-volume.js';
  import { aircraftSummary } from '../aircraft/configuration-label.js';

  const { aircraft, client, glidePerformance, load, navigation, pilots, qnh, replay, settings } =
    getAppContext();

  afterNavigate(recordMapOrigin);

  let newFlightDialogOpen = $state(false);
  let newFlightPending = $state(false);
  let newFlightFailed = $state(false);
  let quitDialogOpen = $state(false);

  const activeAircraft = $derived.by(() => {
    if (!aircraft.current) return undefined;
    let { activeAircraftId, activeConfigurationId } = aircraft.current;
    let active = aircraft.current.aircraft.find(({ id }) => id === activeAircraftId);
    return (
      active && {
        registration: aircraftRegistration(active),
        summary: aircraftSummary(active, activeConfigurationId),
      }
    );
  });
  const macCready = $derived.by(() => {
    let quantity = macCreadyQuantity(settings.current.units.verticalSpeed);
    return {
      value: formatDisplayQuantity(glidePerformance.current.macCready, quantity),
      unit: quantity.unit,
    };
  });
  const water = $derived.by(() => {
    let unit = settings.current.units.volume;
    let tanks = glidePerformance.current.water;
    if (tanks.length === 0) return null;
    let liters = tanks.reduce((total, tank) => total + tank.liters, 0);
    let capacity = tanks.reduce((total, tank) => total + tank.capacityLiters, 0);
    return { value: formatTankVolume(liters, capacity, unit), unit };
  });
  const tooHeavy = $derived.by(() => {
    let { takeoffMass } = load.current;
    return (
      takeoffMass !== null &&
      takeoffMass.max !== null &&
      takeoffMass.totalKilograms > takeoffMass.max
    );
  });
  const buildDate = $derived(
    new Intl.DateTimeFormat(settings.current.locale ?? getLocale(), { dateStyle: 'medium' }).format(
      new Date(__BUILD_TIMESTAMP__),
    ),
  );

  function openNewFlightDialog(): void {
    newFlightFailed = false;
    newFlightDialogOpen = true;
  }

  async function startNewFlight(): Promise<void> {
    newFlightPending = true;
    newFlightFailed = false;
    try {
      await client.startNewFlight();
      newFlightDialogOpen = false;
    } catch {
      newFlightFailed = true;
    } finally {
      newFlightPending = false;
    }
  }

  function quit(): void {
    void client.quit().catch((error: unknown) => {
      console.error('Failed to quit', error);
    });
  }
</script>

<MainMenuScreen
  aircraft={activeAircraft}
  {...pilots.active?.name && { pilot: pilots.active.name }}
  {tooHeavy}
  developerMode={settings.current.developerMode}
  {macCready}
  bugs={glidePerformance.current.bugs}
  {water}
  onOpenPerformance={() => void openControlSheet('/(control-sheet)/performance')}
  qnh={qnh.current}
  onOpenQnh={() => void openControlSheet('/(control-sheet)/qnh')}
  onOpenTask={() => void openControlSheet(taskRoute(navigation.task.points.length))}
  onOpenWeather={() => void openControlSheet('/weather')}
  {buildDate}
  onOpenReplay={() => void replay.open()}
  {...replay.current
    ? { replayFile: replay.current.fileName }
    : { onNewFlight: openNewFlightDialog }}
  onQuit={() => (quitDialogOpen = true)}
/>

<ConfirmDialog
  bind:open={newFlightDialogOpen}
  title={m.new_flight_confirm_title()}
  description={m.new_flight_confirm_hint()}
  cancelLabel={m.cancel()}
  confirmLabel={m.new_flight()}
  pending={newFlightPending}
  error={newFlightFailed ? m.new_flight_failed() : undefined}
  onCancel={() => (newFlightDialogOpen = false)}
  onConfirm={() => void startNewFlight()}
/>

<ConfirmDialog
  bind:open={quitDialogOpen}
  title={m.quit_app_confirm_title()}
  description={m.quit_app_hint()}
  cancelLabel={m.cancel()}
  confirmLabel={m.quit_app()}
  onCancel={() => (quitDialogOpen = false)}
  onConfirm={quit}
/>
