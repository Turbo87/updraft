<script lang="ts">
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { AircraftSuggestionRecord } from '#lib/protocol/generated/AircraftSuggestionRecord.js';
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';

  import { resolve } from '$app/paths';

  import Card from '#lib/Card.svelte';
  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import SavedTextField from '#lib/SavedTextField.svelte';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import { MAX_COMPETITION_ID_LENGTH, MAX_NAME_LENGTH } from '#lib/text-limits.js';
  import TextField from '#lib/TextField.svelte';
  import AircraftDatabaseValue from '../../AircraftDatabaseValue.svelte';
  import { comparisonKey } from '../../comparison-key.js';
  import { distinctValues } from '../../flarmnet-search.svelte.js';
  import SuggestionButtons from '../../SuggestionButtons.svelte';
  import PresetTextField from '../PresetTextField.svelte';

  type Props = {
    aircraft: PublishedAircraft;
    /** The registrations of the other aircraft in the list. */
    otherRegistrations: string[];
    /** The records in the aircraft database for the registration. */
    records: AircraftSuggestionRecord[];
    /** The radio IDs that the connected FLARM devices transmit. */
    flarmRadioIds: string[];
    onChange: (change: AircraftChange) => Promise<void>;
  };

  const radioIdsHeading = $props.id();

  let { aircraft, otherRegistrations, records, flarmRadioIds, onChange }: Props = $props();

  let competitionIdField = $state<SavedTextField>();
  let typeNameField = $state<PresetTextField>();
  let otherRadioId = $state('');
  let radioIdProblem = $state<string>();
  let radioIdsFailed = $state(false);

  /** The name of another type would not match the values of a preset. */
  let suggestedTypeNames = $derived(
    aircraft.presetId === null
      ? distinctValues(records, 'typeName').filter((name) => name !== aircraft.typeName)
      : [],
  );
  let suggestedCompetitionIds = $derived(
    distinctValues(records, 'competitionId').filter((id) => id !== aircraft.competitionId),
  );
  let suggestedRadioIds = $derived(
    [...new Set([...flarmRadioIds, ...records.map(({ radioId }) => radioId)])].filter(
      (radioId) => !aircraft.radioIds.includes(radioId),
    ),
  );

  function registrationHint(registration: string): string | undefined {
    let key = comparisonKey(registration);
    if (key && otherRegistrations.some((entry) => comparisonKey(entry) === key)) {
      return m.aircraft_already_listed({ registration });
    }
    return aircraft.registration === null ? m.example_aircraft_hint() : undefined;
  }

  async function changeRadioIds(change: AircraftChange): Promise<void> {
    radioIdsFailed = false;
    try {
      await onChange(change);
    } catch {
      radioIdsFailed = true;
    }
  }

  async function addOtherRadioId(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    let radioId = otherRadioId.trim().toUpperCase();
    if (!/^[0-9A-F]{6}$/.test(radioId)) {
      radioIdProblem = m.radio_id_invalid();
      return;
    }
    await changeRadioIds({ type: 'addRadioId', radioId });
    if (!radioIdsFailed) otherRadioId = '';
  }
</script>

{#snippet flarmDetail(radioId: string)}
  {#if flarmRadioIds.includes(radioId)}
    <span class="detail">{m.connected_flarm_label()}</span>
  {/if}
{/snippet}

<ScreenScaffold
  backHref={resolve('/aircraft/[id]', { id: aircraft.id })}
  backLabel={m.back_to_aircraft()}
  title={m.identity_heading()}
>
  <div class="sections">
    <Card>
      <div class="fields">
        <SavedTextField
          label={m.registration_label()}
          placeholder="D-1234"
          maxlength={MAX_NAME_LENGTH}
          autocapitalize="characters"
          spellcheck={false}
          value={aircraft.registration ?? ''}
          normalize={(text) => text.trim().toUpperCase()}
          validate={(text) => (text ? undefined : m.registration_missing())}
          hint={registrationHint}
          onSave={(registration) => onChange({ type: 'registration', registration })}
        />
        <PresetTextField
          bind:this={typeNameField}
          label={m.aircraft_type_label()}
          placeholder={aircraft.presetTypeName ?? undefined}
          maxlength={MAX_NAME_LENGTH}
          spellcheck={false}
          value={aircraft.typeName ?? ''}
          presetValue={aircraft.presetTypeName}
          onSave={(typeName) => onChange({ type: 'typeName', typeName })}
        />
        <SuggestionButtons
          values={suggestedTypeNames}
          onSelect={(name) => typeNameField?.replace(name)}
        />
        <SavedTextField
          bind:this={competitionIdField}
          label={m.competition_id_label()}
          maxlength={MAX_COMPETITION_ID_LENGTH}
          autocapitalize="characters"
          spellcheck={false}
          value={aircraft.competitionId ?? ''}
          onSave={(text) => onChange({ type: 'competitionId', competitionId: text || null })}
        />
        <SuggestionButtons
          values={suggestedCompetitionIds}
          onSelect={(id) => competitionIdField?.replace(id)}
        />
      </div>
    </Card>

    <section aria-labelledby={radioIdsHeading}>
      <h2 id={radioIdsHeading}>{m.radio_ids_label()}</h2>
      <Card>
        <ul>
          {#each aircraft.radioIds as radioId (radioId)}
            <li>
              <div>
                <span class="radio-id">{radioId}</span>
                {@render flarmDetail(radioId)}
              </div>
              <IconButton
                icon="i-mdi-delete-outline"
                label={m.remove_radio_id({ id: radioId })}
                onclick={() => void changeRadioIds({ type: 'removeRadioId', radioId })}
              />
            </li>
          {/each}
          {#each suggestedRadioIds as radioId (radioId)}
            {let record = $derived(records.find((record) => record.radioId === radioId))}
            {let detail = $derived(
              [record?.typeName, record?.competitionId].filter(Boolean).join(', '),
            )}
            <li class="suggestion">
              <div>
                <span class="radio-id">{radioId}</span>
                {@render flarmDetail(radioId)}
                {#if detail}
                  <span class="detail"><AircraftDatabaseValue value={detail} /></span>
                {/if}
              </div>
              <IconButton
                icon="i-mdi-plus"
                label={m.add_radio_id({ id: radioId })}
                onclick={() => void changeRadioIds({ type: 'addRadioId', radioId })}
              />
            </li>
          {/each}
        </ul>
        <form onsubmit={(event) => void addOtherRadioId(event)}>
          <TextField
            label={m.other_radio_id_label()}
            error={radioIdProblem ?? (radioIdsFailed ? m.change_failed() : undefined)}
            maxlength={6}
            autocapitalize="characters"
            autocomplete="off"
            enterkeyhint="done"
            spellcheck={false}
            oninput={() => (radioIdProblem = undefined)}
            bind:value={otherRadioId}
          />
          <div class="action">
            <IconButton icon="i-mdi-plus" label={m.other_radio_id_add()} type="submit" />
          </div>
        </form>
      </Card>
      <p>{m.radio_ids_device_hint()}</p>
    </section>
  </div>
</ScreenScaffold>

<style>
  .sections {
    display: grid;
    gap: var(--space-6);
  }

  .fields {
    display: grid;
    gap: var(--space-4);
    padding: var(--space-4) var(--space-5) var(--space-5);
  }

  form {
    display: flex;
    gap: var(--space-3);
  }

  form > :global(:first-child) {
    flex: 1;
    min-width: 0;
  }

  /* The margin is the height of the label above the field. */
  .action {
    margin-block-start: calc(1lh + 0.375rem);
    font: var(--text-row-label);
  }

  h2 {
    margin: 0 var(--space-1) var(--space-2);
    color: var(--color-text-muted);
    font: var(--text-section-title);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  p {
    margin: var(--space-2) var(--space-1) 0;
    color: var(--color-text-muted);
    font: var(--text-caption);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    box-sizing: border-box;
    min-height: var(--target-flight);
    padding: var(--space-2) var(--space-5);
    border-block-end: 1px solid var(--color-separator);
  }

  .suggestion {
    background: light-dark(var(--color-blue-50), var(--color-blue-950));
  }

  /* The normal surface of the button is almost the same colour as this row. */
  .suggestion > :global(button:not(:active)) {
    background: var(--color-card-surface);
  }

  li > div {
    display: grid;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .radio-id {
    color: var(--color-value-text);
    font: var(--text-row-value);
    font-variant-numeric: tabular-nums;
  }

  .detail {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  form {
    padding: var(--space-4) var(--space-5) var(--space-5);
  }
</style>
