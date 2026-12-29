<!--
@component
The start, the stop, the duration, and the altitude change of an engine run. While the engine runs,
the duration and the altitude change go up to the newest sample of the flight recording.
-->

<script lang="ts">
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
  import type { TrailEngineRun } from '#lib/protocol/generated/TrailEngineRun.js';
  import type { TrailSample } from '#lib/protocol/generated/TrailSample.js';

  import { formatRunDuration, formatRunTime } from '#lib/engine-run-format.js';
  import { m } from '#lib/paraglide/messages.js';
  import { formatSigned } from '#lib/quantity.js';
  import { convertAltitude } from '#lib/units.js';

  type Props = {
    run: TrailEngineRun;
    /** The newest sample of the flight recording. */
    newest: Pick<TrailSample, 'unixMilliseconds' | 'altitudeMslMeters'>;
    altitudeUnit: AltitudeUnit;
  };

  let { run, newest, altitudeUnit }: Props = $props();

  const altitudeChange = $derived.by(() => {
    let from = run.startAltitudeMslMeters;
    let to = run.stop === null ? newest.altitudeMslMeters : run.stopAltitudeMslMeters;
    if (from === null || to === null) return '–';
    return `${formatSigned(convertAltitude(to - from, altitudeUnit))} ${altitudeUnit}`;
  });
</script>

<dl>
  <div>
    <dt>{m.engine_run_start()}</dt>
    <dd>{formatRunTime(run.start, 'medium')}</dd>
  </div>
  <div>
    <dt>{m.engine_run_stop()}</dt>
    <dd>{run.stop === null ? '–' : formatRunTime(run.stop, 'medium')}</dd>
  </div>
  <div>
    <dt>{m.engine_run_duration()}</dt>
    <dd>{formatRunDuration(run, newest.unixMilliseconds)}</dd>
  </div>
  <div>
    <dt>{m.engine_run_altitude_change()}</dt>
    <dd>{altitudeChange}</dd>
  </div>
</dl>

<style>
  dl {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-3) var(--space-4);
    margin: 0;
    padding: var(--space-2) var(--space-4) var(--space-4);
  }

  dt {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  dd {
    margin: 0;
    font: var(--text-value-sm);
    font-variant-numeric: tabular-nums;
  }
</style>
