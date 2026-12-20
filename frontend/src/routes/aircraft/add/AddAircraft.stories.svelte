<script module lang="ts">
  import type { AircraftSuggestions } from '#lib/protocol/generated/AircraftSuggestions.js';

  import {
    ka8SuggestionsFixture,
    ls8SuggestionsFixture,
    presetFamiliesFixture,
    suggestionsFixture,
  } from '#lib/aircraft-presets.fixture.js';
  import preview from '../../../../.storybook/preview';
  import AddAircraft from './AddAircraft.svelte';
  import { AircraftDraft } from './draft.svelte.js';

  const families = presetFamiliesFixture();
  const ls8 = families[3]!.presets[0]!;

  function draft(suggestions: AircraftSuggestions): AircraftDraft {
    let draft = new AircraftDraft(async () => suggestions);
    draft.families = families;
    draft.registration = 'D-0008';
    draft.selectPreset(ls8);
    draft.toggleConfiguration('15m');
    draft.toggleConfiguration('18m');
    return draft;
  }

  function draftWithoutPreset(): AircraftDraft {
    let draft = new AircraftDraft(async () => ka8SuggestionsFixture());
    draft.families = families;
    draft.registration = 'D-0022';
    draft.skipPreset();
    return draft;
  }

  const { Story } = preview.meta({
    title: 'Screens/Add aircraft',
    component: AddAircraft,
    parameters: { layout: 'fullscreen' },
    args: {
      draft: draft(ls8SuggestionsFixture()),
      page: 'registration',
      knownRegistrations: [],
      loadingFailed: false,
      onRetry: () => {},
      onBack: () => {},
      onOpen: () => {},
      onAdd: async () => {},
    },
  });
</script>

<Story name="Registration" />
<Story name="Known registration" args={{ knownRegistrations: ['D-0008'] }} />
<Story name="Suggested types" args={{ page: 'type' }} />
<Story name="All types" args={{ page: 'type', draft: draft(suggestionsFixture()) }} />
<Story name="Types unavailable" args={{ page: 'type', loadingFailed: true }} />
<Story name="Type without a preset" args={{ page: 'type', draft: draftWithoutPreset() }} />
<Story name="Type name" args={{ page: 'type-name', draft: draftWithoutPreset() }} />
<Story name="Configurations" args={{ page: 'configurations' }} />
<Story name="Competition ID" args={{ page: 'competition-id' }} />
<Story name="Radio IDs" args={{ page: 'radio-ids' }} />
<Story name="Fly it now" args={{ page: 'fly' }} />
