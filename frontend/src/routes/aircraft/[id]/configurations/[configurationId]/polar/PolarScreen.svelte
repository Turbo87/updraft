<script lang="ts">
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { PolarPreview } from '#lib/protocol/generated/PolarPreview.js';
  import type { PolarValues } from '#lib/protocol/generated/PolarValues.js';
  import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { untrack } from 'svelte';

  import Button from '#lib/Button.svelte';
  import Card from '#lib/Card.svelte';
  import { closeOnBack } from '#lib/close-on-back.svelte.js';
  import ConfirmDialog from '#lib/ConfirmDialog.svelte';
  import { selectText } from '#lib/field-focus.js';
  import { m } from '#lib/paraglide/messages.js';
  import {
    formatDisplayQuantity,
    formatQuantity,
    parseQuantity,
    sinkQuantity,
    speedQuantity,
    wingAreaQuantity,
  } from '#lib/quantity.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import TextField from '#lib/TextField.svelte';
  import PresetTextField from '../../../PresetTextField.svelte';
  import { isSamePolar, PolarDraft } from './polar-draft.svelte.js';
  import PolarChart from './PolarChart.svelte';

  type Props = {
    configuration: PublishedAircraftConfiguration;
    /** Names the aircraft and the configuration below the title. */
    subtitle: string;
    units: UnitSettings;
    backLabel: string;
    onLeave: () => void;
    previewPolar: (polar: PolarValues) => Promise<PolarPreview>;
    onChange: (change: AircraftChange) => Promise<void>;
  };

  let { configuration, subtitle, units, backLabel, onLeave, previewPolar, onChange }: Props =
    $props();

  const headingId = $props.id();

  /**
   * Each change of an aircraft publishes new objects. The text changes only with the values, so that
   * another change keeps the draft.
   */
  let draftKey = $derived(JSON.stringify([configuration.polar?.values ?? null, units]));
  let draft = $derived.by(() => {
    let [saved, units] = JSON.parse(draftKey) as [PolarValues | null, UnitSettings];
    return untrack(() => new PolarDraft(saved, units));
  });
  /** The last answer from the core for the values in the fields. */
  let answer = $state.raw<{ polar: PolarValues; preview: PolarPreview }>();
  let pending = $state(false);
  let failed = $state(false);
  let confirming = $state(false);

  let { polar: saved, presetPolar: preset } = $derived(configuration);
  let usesPreset = $derived(preset !== null && isSamePolar(saved?.values ?? null, preset.values));
  let known = $derived(
    [saved, preset].find((entry) => entry !== null && isSamePolar(entry.values, draft.polar)),
  );
  let preview = $derived.by<PolarPreview | null>(() => {
    if (draft.polar === null) return null;
    let evaluation = known?.evaluation;
    if (evaluation) return { coefficients: evaluation.coefficients, evaluation };
    // The previous curve stays until the core answers.
    return answer?.preview ?? null;
  });
  let unusable = $derived(preview !== null && preview.evaluation === null);
  /** Empty fields remove the polar of an aircraft that has no preset value. */
  let removes = $derived(draft.empty && preset === null);
  let canSave = $derived(removes || (draft.polar !== null && !unusable));

  let curveLabel = $derived.by(() => {
    let isPreset = preset !== null && isSamePolar(draft.polar, preset.values);
    if (unusable) return m.polar_curve_unusable();
    if (draft.changed) return isPreset ? m.polar_new_preset() : m.polar_new();
    return isPreset ? m.polar_preset() : m.polar_saved();
  });
  /** The polar that the visible button goes back to. */
  let reference = $derived.by(() => {
    if (draft.changed) {
      let label = usesPreset ? m.polar_saved_preset() : m.polar_saved();
      return saved && { coefficients: saved.evaluation.coefficients, label };
    }
    if (usesPreset || !preset) return null;
    return { coefficients: preset.evaluation.coefficients, label: m.polar_preset() };
  });
  let figures = $derived.by(() => {
    let evaluation = preview?.evaluation;
    if (!evaluation) return [];
    let speed = speedQuantity(units.speed);
    let sink = sinkQuantity(units.verticalSpeed);
    // A value and its unit stay on one line.
    let speedText = (value: number) => `${Math.round(value * speed.factor)}\u00a0${speed.unit}`;
    let { min } = sink.decimals;
    let minSink = formatDisplayQuantity(evaluation.minSinkMetersPerSecond, {
      ...sink,
      decimals: { min, max: min },
    });
    return [
      m.polar_best_glide({
        ratio: Math.round(evaluation.bestGlideRatio),
        speed: speedText(evaluation.bestGlideSpeedMetersPerSecond),
      }),
      m.polar_min_sink({
        sink: `${minSink}\u00a0${sink.unit}`,
        speed: speedText(evaluation.minSinkSpeedMetersPerSecond),
      }),
    ];
  });
  let problem = $derived.by(() => {
    if (failed) return m.aircraft_change_failed();
    if (unusable) return m.polar_unusable();
    return undefined;
  });
  let status = $derived.by(() => {
    if (draft.polar === null && !removes) return m.polar_incomplete();
    return saved ? m.polar_unsaved_replaces() : m.polar_unsaved();
  });

  let area = $derived(wingAreaQuantity(units.wingLoading));

  $effect(() => {
    let { polar } = draft;
    if (polar === null || known) return;
    let current = true;
    void previewPolar(polar).then(
      (preview) => {
        if (current) answer = { polar, preview };
      },
      (error: unknown) => console.error('Could not calculate the curve of the polar', error),
    );
    return () => (current = false);
  });

  // The system Back asks before it discards the changes, like the button in the title bar.
  closeOnBack(
    () => draft.changed,
    () => (confirming = true),
  );

  function leave(): void {
    if (draft.changed) confirming = true;
    else onLeave();
  }

  function discardAndLeave(): void {
    confirming = false;
    draft.discard();
    onLeave();
  }

  async function save(): Promise<void> {
    pending = true;
    failed = false;
    try {
      await onChange({ type: 'polar', configurationId: configuration.id, polar: draft.polar });
    } catch {
      failed = true;
    } finally {
      pending = false;
    }
  }

  /** Enter goes to the next field, and closes the keyboard on the last one. */
  function leaveField(event: KeyboardEvent): void {
    if (event.key !== 'Enter' || !(event.currentTarget instanceof HTMLElement)) return;
    event.preventDefault();
    let fields = [...event.currentTarget.querySelectorAll('input')];
    let next = fields[fields.findIndex((field) => field === event.target) + 1];
    if (next) next.focus();
    else if (event.target instanceof HTMLElement) event.target.blur();
  }

  function wingAreaText(value: number | null): string | null {
    return value === null ? null : formatQuantity(value, area);
  }
</script>

<ScreenScaffold {backLabel} onBack={leave} title={m.polar_and_wing_area_heading()} {subtitle}>
  <div class="sections">
    {#if preset === null && configuration.presetConfigurationId !== null}
      <p class="hint">{m.preset_unknown_hint()}</p>
    {/if}
    <section aria-labelledby={headingId}>
      <div class="heading">
        <h2 id={headingId}>{m.polar_heading()}</h2>
        {#if preset && !usesPreset && !draft.changed}
          <Button variant="secondary" onclick={() => draft.fill(preset.values)}>
            <span aria-hidden="true" class="i-mdi-undo-variant undo"></span>
            {m.use_preset_polar()}
          </Button>
        {/if}
      </div>
      <Card>
        {#if preview || reference}
          <div class="block">
            <PolarChart
              curve={preview && { coefficients: preview.coefficients, label: curveLabel }}
              {unusable}
              points={draft.polar?.points ?? []}
              {reference}
              {units}
            />
            <div class="figures">
              {#each figures as figure (figure)}<p>{figure}</p>{/each}
            </div>
          </div>
        {:else if !saved}
          <p class="block missing">{m.polar_missing_hint()}</p>
        {/if}
        <!-- The fields handle Enter, so the group needs no keyboard access of its own. -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="block fields" onkeydown={leaveField}>
          <div class="table">
            <span></span>
            <span class="label">
              {m.polar_speed_label()}
              <span class="unit">({draft.points[0].speed.quantity.unit})</span>
            </span>
            <span class="label">
              {m.polar_sink_label()}
              <span class="unit">({draft.points[0].sink.quantity.unit})</span>
            </span>
            {#each draft.points as { speed, sink }, index (index)}
              <span class="label">{index + 1}</span>
              <TextField
                label={m.polar_point_speed_label({ point: index + 1 })}
                labelHidden
                unit={speed.quantity.unit}
                inputmode="decimal"
                autocomplete="off"
                enterkeyhint="next"
                onfocus={selectText}
                bind:value={speed.text}
              />
              <TextField
                label={m.polar_point_sink_label({ point: index + 1 })}
                labelHidden
                unit={sink.quantity.unit}
                inputmode="decimal"
                autocomplete="off"
                enterkeyhint="next"
                onfocus={selectText}
                bind:value={sink.text}
              />
            {/each}
          </div>
          <TextField
            label={m.reference_mass_label()}
            unit={draft.mass.quantity.unit}
            inputmode="decimal"
            autocomplete="off"
            enterkeyhint="done"
            onfocus={selectText}
            bind:value={draft.mass.text}
          />
          {#if draft.changed}
            <div class="unsaved">
              {#if problem}
                <p class="error" role="alert">{problem}</p>
              {:else}
                <p role="status">{status}</p>
              {/if}
              <div class="buttons">
                <Button
                  size="large"
                  variant="secondary"
                  disabled={pending}
                  onclick={() => draft.discard()}
                >
                  {m.discard_changes()}
                </Button>
                <Button
                  size="large"
                  disabled={!canSave}
                  loading={pending}
                  onclick={() => void save()}
                >
                  {m.save()}
                </Button>
              </div>
            </div>
          {/if}
        </div>
      </Card>
    </section>

    <Card>
      <div class="block">
        <PresetTextField
          label={m.wing_area_label()}
          unit={area.unit}
          inputmode="decimal"
          value={wingAreaText(configuration.wingArea) ?? ''}
          presetValue={wingAreaText(configuration.presetWingArea)}
          validate={(text) =>
            text === '' || (parseQuantity(text, area) ?? 0) > 0 ? undefined : m.wing_area_invalid()}
          onSave={(text) =>
            onChange({
              type: 'wingArea',
              configurationId: configuration.id,
              wingArea: text === null ? null : parseQuantity(text, area),
            })}
        />
      </div>
    </Card>
  </div>
</ScreenScaffold>

<ConfirmDialog
  bind:open={confirming}
  title={m.discard_changes_question()}
  description={m.discard_polar_hint()}
  cancelLabel={m.keep_editing()}
  confirmLabel={m.discard_changes()}
  onCancel={() => (confirming = false)}
  onConfirm={discardAndLeave}
/>

<style>
  .sections {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-5);
  }

  .heading {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    min-height: var(--target-min);
    margin: 0 var(--space-1) var(--space-2);
  }

  h2 {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-section-title);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  .undo {
    font-size: 1.375rem;
  }

  .block {
    padding: var(--space-4);
  }

  .block + .block {
    border-block-start: 1px solid var(--color-separator);
  }

  p {
    margin: 0;
    font: var(--text-row-detail);
  }

  /* The height stays the same while the values change. */
  .figures {
    min-height: 2lh;
    font: var(--text-row-detail);
    margin-block-start: var(--space-2);
    color: var(--color-text-muted);
  }

  .hint,
  .missing {
    color: var(--color-text-muted);
  }

  .fields {
    container-type: inline-size;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
  }

  .table {
    display: grid;
    grid-template-columns: auto repeat(2, minmax(0, 1fr));
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }

  .label {
    color: var(--color-text-muted);
    font: var(--text-row-label);
  }

  .unit {
    display: none;
  }

  /* With large text, the fields have no space for the units. The headings show them instead. */
  @container (max-width: 17rem) {
    .table {
      --text-field-unit-display: none;
    }

    .unit {
      display: inline;
    }
  }

  .unsaved {
    display: grid;
    gap: var(--space-3);
  }

  .error {
    color: var(--color-error-text);
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
  }

  .buttons > :global(button) {
    flex: 1 1 auto;
  }
</style>
