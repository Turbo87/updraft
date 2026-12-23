<script lang="ts">
  import type { AircraftPreset } from '#lib/protocol/generated/AircraftPreset.js';
  import type { AddAircraftPage, AircraftDraft, Step } from './draft.svelte.js';

  import { untrack } from 'svelte';

  import Button from '#lib/Button.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { MAX_COMPETITION_ID_LENGTH, MAX_NAME_LENGTH } from '#lib/text-limits.js';
  import TextField from '#lib/TextField.svelte';
  import { comparisonKey } from '../comparison-key.js';
  import { distinctValues } from '../flarmnet-search.svelte.js';
  import SuggestionButtons from '../SuggestionButtons.svelte';
  import TailFin from '../TailFin.svelte';
  import AnswerCard from './AnswerCard.svelte';
  import { configurationNames } from './configuration-names.js';
  import PresetList from './PresetList.svelte';
  import WalkFrame from './WalkFrame.svelte';

  type Props = {
    draft: AircraftDraft;
    page: AddAircraftPage;
    /** The registrations in the aircraft list. */
    knownRegistrations: string[];
    /** Whether the catalog of the presets could not load. */
    loadingFailed: boolean;
    onRetry: () => void;
    onBack: () => void;
    onOpen: (page: AddAircraftPage) => void;
    /**
     * Adds the aircraft. `fly` is the index of the configuration that becomes active, and `null` keeps
     * the active aircraft.
     */
    onAdd: (fly: number | null) => Promise<void>;
  };

  let { draft, page, knownRegistrations, loadingFailed, onRetry, onBack, onOpen, onAdd }: Props =
    $props();

  let pending = $state(false);
  let failed = $state(false);

  /** Only an empty field takes the focus, so that the keyboard stays closed after Back. */
  const focusRegistration = untrack(() => draft.registration === '');

  let step = $derived<Step>(page === 'types' ? 'type' : page);
  let frame = $derived({ index: draft.steps.indexOf(step), count: draft.steps.length, onBack });
  let records = $derived(draft.suggestions?.records ?? []);
  let recordTypes = $derived(distinctValues(records, 'typeName'));
  let recordCompetitionIds = $derived(distinctValues(records, 'competitionId'));
  let competitionId = $derived(draft.competitionId.trim());
  let known = $derived(
    draft.name !== '' &&
      knownRegistrations.some((entry) => comparisonKey(entry) === comparisonKey(draft.name)),
  );
  let typeTitle = $derived.by(() => {
    let registration = draft.name;
    let [first, ...others] = draft.suggestedFamilies;
    return first && first.presets.length > 1 && others.length === 0
      ? m.aircraft_variant_question({ family: first.name, registration })
      : m.aircraft_type_question({ registration });
  });
  let missingTypeHint = $derived.by(() => {
    if (!draft.suggestions?.databaseAvailable) return undefined;
    let types = draft.suggestions.unknownTypes.join(', ');
    if (types) return m.aircraft_database_unknown_types({ types });
    return records.length === 0 ? m.aircraft_database_no_entry() : undefined;
  });

  function openNext(): void {
    let next = draft.steps[draft.steps.indexOf(step) + 1];
    if (next) onOpen(next);
  }

  function select(preset: AircraftPreset): void {
    draft.selectPreset(preset);
    openNext();
  }

  function skipPreset(): void {
    draft.skipPreset();
    openNext();
  }

  function submitTypeName(event: SubmitEvent): void {
    event.preventDefault();
    openNext();
  }

  function submitRegistration(event: SubmitEvent): void {
    event.preventDefault();
    if (draft.name) openNext();
  }

  function submitCompetitionId(event: SubmitEvent): void {
    event.preventDefault();
    if (competitionId) openNext();
  }

  async function add(fly: number | null): Promise<void> {
    pending = true;
    failed = false;
    try {
      await onAdd(fly);
    } catch {
      failed = true;
    } finally {
      pending = false;
    }
  }
</script>

{#snippet withoutPreset()}
  <Button size="large" variant="secondary" onclick={skipPreset}>
    {m.continue_without_preset()}
  </Button>
{/snippet}

<!-- The key resets the scroll position for each page. -->
{#key page}
  {#if page === 'registration'}
    <WalkFrame {...frame} title={m.aircraft_registration_question()}>
      <form onsubmit={submitRegistration}>
        <TextField
          label={m.registration_label()}
          placeholder="D-1234"
          hint={known ? m.aircraft_already_listed({ registration: draft.name }) : undefined}
          maxlength={MAX_NAME_LENGTH}
          autofocus={focusRegistration}
          autocapitalize="characters"
          autocomplete="off"
          enterkeyhint="next"
          spellcheck={false}
          bind:value={draft.registration}
        />
        <Button type="submit" size="large" disabled={!draft.name}>{m.next()}</Button>
      </form>
      <p class="found" role="status">
        {#if records.length > 0}
          <span aria-hidden="true" class="i-mdi-check-circle"></span>
          <span>
            <span class="sr-only">{m.aircraft_database_label()}:</span>
            {[...recordTypes, ...recordCompetitionIds].join(', ') || draft.name}
          </span>
        {/if}
      </p>
    </WalkFrame>
  {:else if loadingFailed && step === 'type'}
    <WalkFrame
      {...frame}
      title={m.aircraft_type_question({ registration: draft.name })}
      registration={draft.name}
    >
      <p class="error" role="alert">{m.aircraft_types_load_failed()}</p>
      <Button size="large" onclick={onRetry}>{m.retry()}</Button>
    </WalkFrame>
  {:else if page === 'type' && draft.suggestedPresets.length > 0}
    <WalkFrame
      {...frame}
      title={typeTitle}
      registration={draft.name}
      hint={m.aircraft_database_types({ types: recordTypes.join(', ') })}
    >
      {#each draft.suggestedPresets as preset (preset.id)}
        <AnswerCard
          label={preset.name}
          detail={configurationNames(preset)}
          selected={draft.preset?.id === preset.id}
          onclick={() => select(preset)}
        />
      {/each}
      <Button size="large" variant="secondary" onclick={() => onOpen('types')}>
        {m.other_aircraft_type()}
      </Button>
      {@render withoutPreset()}
    </WalkFrame>
  {:else if step === 'type'}
    <WalkFrame
      {...frame}
      title={m.aircraft_type_question({ registration: draft.name })}
      registration={draft.name}
      hint={page === 'types' ? undefined : missingTypeHint}
    >
      {@render withoutPreset()}
      {#if draft.families}
        <PresetList
          families={draft.families}
          bind:search={draft.typeSearch}
          onSelect={(preset) => select(preset)}
        />
      {/if}
    </WalkFrame>
  {:else if page === 'type-name'}
    <WalkFrame
      {...frame}
      title={m.aircraft_type_name_question()}
      hint={m.aircraft_type_name_hint()}
    >
      <form onsubmit={submitTypeName}>
        <TextField
          label={m.aircraft_type_label()}
          maxlength={MAX_NAME_LENGTH}
          autocomplete="off"
          enterkeyhint="next"
          spellcheck={false}
          bind:value={draft.typeName}
        />
        <!-- The field already contains a single suggestion. -->
        {#if draft.suggestedTypeNames.length > 1}
          <SuggestionButtons
            values={draft.suggestedTypeNames}
            selected={draft.typeName}
            onSelect={(name) => (draft.typeName = name)}
          />
        {/if}
        <Button type="submit" size="large">
          {draft.typeName.trim() ? m.next() : m.skip()}
        </Button>
      </form>
    </WalkFrame>
  {:else if page === 'configurations'}
    <WalkFrame
      {...frame}
      title={m.aircraft_configurations_question()}
      hint={m.aircraft_configurations_hint()}
    >
      {#each draft.preset?.configurations ?? [] as { id, name } (id)}
        <AnswerCard
          kind="check"
          label={name ?? id}
          selected={draft.configurationIds.includes(id)}
          onclick={() => draft.toggleConfiguration(id)}
        />
      {/each}
      <Button size="large" disabled={draft.configurationIds.length === 0} onclick={openNext}>
        {m.next()}
      </Button>
    </WalkFrame>
  {:else if page === 'competition-id'}
    <WalkFrame {...frame} title={m.competition_id_question()}>
      <form onsubmit={submitCompetitionId}>
        <div class="fin">
          <TailFin {competitionId} />
          <TextField
            label={m.competition_id_label()}
            placeholder="AB"
            maxlength={MAX_COMPETITION_ID_LENGTH}
            autocapitalize="characters"
            autocomplete="off"
            enterkeyhint="next"
            spellcheck={false}
            bind:value={draft.competitionId}
          />
        </div>
        <SuggestionButtons
          values={recordCompetitionIds}
          selected={competitionId}
          onSelect={(id) => (draft.competitionId = id)}
        />
        <Button type="submit" size="large" disabled={!competitionId}>{m.next()}</Button>
        <Button
          size="large"
          variant="secondary"
          onclick={() => {
            draft.competitionId = '';
            openNext();
          }}
        >
          {m.no_competition_id()}
        </Button>
      </form>
    </WalkFrame>
  {:else if page === 'radio-ids'}
    <WalkFrame
      {...frame}
      title={m.radio_ids_question({ registration: draft.name })}
      registration={draft.name}
      hint={m.radio_ids_hint()}
    >
      {#each records as { radioId, typeName, competitionId } (radioId)}
        {let detail = $derived([typeName, competitionId].filter(Boolean).join(', '))}
        <AnswerCard
          kind="check"
          label={radioId}
          {detail}
          detailFromDatabase
          selected={draft.radioIds.includes(radioId)}
          onclick={() => draft.toggleRadioId(radioId)}
        />
      {/each}
      <Button size="large" disabled={draft.radioIds.length === 0} onclick={openNext}>
        {m.next()}
      </Button>
      <Button
        size="large"
        variant="secondary"
        onclick={() => {
          draft.radioIds = [];
          openNext();
        }}
      >
        {m.no_radio_ids()}
      </Button>
    </WalkFrame>
  {:else}
    {let configurations = $derived(draft.configurationNames)}
    <WalkFrame
      {...frame}
      title={m.fly_now_question({ registration: draft.name })}
      registration={draft.name}
      hint={m.fly_now_hint()}
    >
      {#if failed}<p class="error" role="alert">{m.add_aircraft_failed()}</p>{/if}
      {#each configurations as name, index (index)}
        <AnswerCard
          primary
          disabled={pending}
          label={name !== null && configurations.length > 1
            ? m.fly_now_with({ configuration: name })
            : m.fly_now_yes()}
          onclick={() => void add(index)}
        />
      {/each}
      <AnswerCard disabled={pending} label={m.fly_now_no()} onclick={() => void add(null)} />
    </WalkFrame>
  {/if}
{/key}

<style>
  form {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
  }

  form :global(input) {
    height: 4.5rem;
    font: 700 2.25rem / 1 var(--font-numeric);
  }

  /* In landscape, the open keyboard leaves space for little more than the field. */
  @media (max-height: 20rem) {
    form :global(input) {
      height: 3rem;
    }
  }

  .found {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    font: var(--text-row-label);
    overflow-wrap: anywhere;
  }

  .found [class^='i-'] {
    flex: 0 0 auto;
    color: var(--color-success-text);
    font-size: 1.625rem;
  }

  .error {
    margin: 0;
    color: var(--color-error-text);
    font: var(--text-row-detail);
  }

  .fin {
    --tail-fin-width: 11rem;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-2);
  }

  .fin > :global(label) {
    width: 100%;
  }

  /* With the open keyboard, a small fin beside the field keeps the buttons visible. */
  @media (max-height: 40rem) {
    .fin {
      --tail-fin-width: 5rem;
      flex-direction: row;
      align-items: flex-end;
      gap: var(--space-4);
    }

    .fin > :global(label) {
      flex: 1;
      min-width: 0;
    }
  }
</style>
