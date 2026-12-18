<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import PinTargetButton from '#lib/PinTargetButton.svelte';
  import OwnAircraftButton from './OwnAircraftButton.svelte';
  import TrafficDetails from './TrafficDetails.svelte';

  const { aircraft, client, instruments, settings, traffic } = getAppContext();
  const trafficId = $derived(page.params.id);
  const locale = $derived(settings.current.locale ?? getLocale());

  /** The address of the target, or `null` for an ID with a type prefix such as `random:`. */
  const radioId = $derived(trafficId && !trafficId.includes(':') ? trafficId : null);
  const activeAircraft = $derived(
    aircraft.current?.aircraft.find(({ id }) => id === aircraft.current?.activeAircraftId),
  );

  let navigationError = $state(false);
  let navigating = $state(false);
  async function navigate() {
    if (!trafficId) return;
    navigating = true;
    navigationError = false;
    try {
      if (await client.setNavigationTarget({ type: 'traffic', id: trafficId })) {
        await goto(resolve('/'));
      } else {
        navigationError = true;
      }
    } catch {
      navigationError = true;
    } finally {
      navigating = false;
    }
  }
  function goBack() {
    history.back();
  }
</script>

<TrafficDetails
  onNavigate={navigate}
  {pinAction}
  {ownAircraftAction}
  {navigationError}
  {navigating}
  backLabel={m.traffic_back()}
  id={trafficId ?? ''}
  {instruments}
  {locale}
  onBack={goBack}
  {traffic}
  units={settings.current.units}
/>

{#snippet pinAction()}{#if trafficId}<PinTargetButton
      target={{ type: 'traffic', id: trafficId }}
    />{/if}{/snippet}

{#snippet ownAircraftAction()}
  {#if activeAircraft && radioId}
    <OwnAircraftButton
      marked={activeAircraft.radioIds.includes(radioId)}
      onChange={(marked) =>
        client.changeAircraft(activeAircraft.id, {
          type: marked ? 'addRadioId' : 'removeRadioId',
          radioId,
        })}
    />
  {/if}
{/snippet}
