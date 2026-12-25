<script lang="ts">
  import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';

  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import NavigateButton from '#lib/NavigateButton.svelte';
  import { targetsMatch } from '#lib/navigation-target.js';
  import { navigationLabel } from '#lib/navigation.js';
  import { m } from '#lib/paraglide/messages.js';
  import PinTargetButton from '#lib/PinTargetButton.svelte';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';

  const { navigation } = getAppContext();
  let selected = $state.raw<{ index: string | undefined; target: NavigationTarget } | null>(null);
  const index = $derived(page.params.index);
  const target = $derived(selected?.index === index ? selected?.target : null);
  // The target stays the same when the list changes, but its name can arrive later.
  const trafficName = $derived(
    navigation.recents.find((recent) => target && targetsMatch(recent.target, target))?.trafficName,
  );
  $effect(() => {
    if (selected?.index !== index && navigation.recents[Number(index)]) {
      selected = { index, target: navigation.recents[Number(index)].target };
    }
  });
</script>

<ScreenScaffold
  title={target ? navigationLabel({ target, trafficName }) : m.navigation_none()}
  backHref={resolve('/navigation')}
  backLabel={m.navigation_heading()}
>
  {#if target && target.type !== 'traffic' && target.type !== 'task'}<p>
      {target.latitudeDegrees.toFixed(5)}°, {target.longitudeDegrees.toFixed(5)}°
    </p>{/if}
  {#snippet actions()}
    {#if target}<NavigateButton {target} /><PinTargetButton {target} />{/if}
  {/snippet}
</ScreenScaffold>
