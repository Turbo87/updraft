<script lang="ts">
  import type { AddAircraftPage } from '../draft.svelte.js';

  import { onMount } from 'svelte';
  import { afterNavigate, goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import AddAircraft from '../AddAircraft.svelte';
  import { AircraftDraft, isAddAircraftPage } from '../draft.svelte.js';

  const { aircraft, client } = getAppContext();

  // This component stays mounted while the pilot moves between the pages, so Back keeps the answers.
  const draft = new AircraftDraft((registration) => client.suggestAircraft(registration));

  let loadingFailed = $state(false);
  /** Keeps the last page visible while the history goes back to the first page. */
  let leaving = $state(false);
  let finishBack: (() => void) | undefined;

  const requestedPage = $derived(page.params.page ?? 'registration');
  const currentPage = $derived<AddAircraftPage | null>(
    leaving
      ? 'fly'
      : isAddAircraftPage(requestedPage) && draft.permits(requestedPage)
        ? requestedPage
        : null,
  );
  const knownRegistrations = $derived(
    aircraft.current?.aircraft.flatMap(({ registration }) => registration ?? []) ?? [],
  );

  onMount(() => void loadFamilies());

  afterNavigate(() => {
    finishBack?.();
    finishBack = undefined;
    // After a reload, the answers are gone, so the pilot starts again.
    if (currentPage === null)
      void goto(resolve('/aircraft/add/[[page]]', {}), { replaceState: true });
  });

  async function loadFamilies(): Promise<void> {
    loadingFailed = false;
    try {
      draft.families = await client.getAircraftPresetFamilies();
    } catch (error) {
      console.error('Could not load aircraft presets', error);
      loadingFailed = true;
    }
  }

  function open(next: AddAircraftPage): void {
    let addAircraftDepth = (page.state.addAircraftDepth ?? 0) + 1;
    void goto(resolve('/aircraft/add/[[page]]', { page: next }), { state: { addAircraftDepth } });
  }

  function back(): void {
    if (page.state.addAircraftDepth) history.back();
    else void goto(resolve('/aircraft'), { replaceState: true });
  }

  async function add(configurationId: string | null): Promise<void> {
    let id = await client.addAircraft(draft.newAircraft(configurationId));
    leaving = true;
    // The page of the aircraft replaces all pages of this flow, so Back returns to the list.
    let depth = page.state.addAircraftDepth ?? 0;
    if (depth > 0) {
      let finished = new Promise<void>((resolve) => (finishBack = resolve));
      history.go(-depth);
      await finished;
    }
    await goto(resolve('/aircraft/[id]', { id }), { replaceState: true });
  }
</script>

{#if currentPage}
  <AddAircraft
    {draft}
    page={currentPage}
    {knownRegistrations}
    {loadingFailed}
    onRetry={() => void loadFamilies()}
    onBack={back}
    onOpen={open}
    onAdd={add}
  />
{/if}
