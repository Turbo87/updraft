<!--
@component
Tells the pilot on the map which point of the task the glider reached, and when it was too low at the finish.
-->

<script lang="ts">
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
  import type { SpeedUnit } from '#lib/protocol/generated/SpeedUnit.js';
  import type { ReachedPoint } from '#lib/task/progress.js';

  import { reachedPointText, tooLowText } from '#lib/task/progress.js';

  type Props = {
    /** Each new object is a new message, also for the same point. `null` hides the message. */
    point: ReachedPoint | null;
    speedUnit: SpeedUnit;
    altitudeUnit: AltitudeUnit;
  };

  let { point, speedUnit, altitudeUnit }: Props = $props();
</script>

<!-- Screen readers announce a message reliably only when its region exists before it. -->
<p role="status">
  <!-- They also announce a message with the same text only when its element is new. -->
  {#key point}
    {#if point}
      <span class="message">
        {reachedPointText(point, speedUnit)}
        {#if point.belowMinimumMeters !== null}
          <span class="warning">{tooLowText(point.belowMinimumMeters, altitudeUnit)}</span>
        {/if}
      </span>
    {/if}
  {/key}
</p>

<style>
  p {
    max-width: 100%;
    margin: 0;
  }

  .message {
    display: block;
    padding: 12px 16px;
    border-radius: var(--radius-card);
    background: var(--color-map-overlay-surface);
    box-shadow: var(--shadow-overlay);
    color: var(--color-map-overlay-text);
    /*
      The size follows large text only up to a limit. A long word then still fits beside the Return to
      position control on a narrow phone.
    */
    font: 600 min(1.25rem, 23px) / 1.2 var(--font-ui);
    text-align: center;
    text-wrap: balance;
  }

  .warning {
    display: block;
    color: var(--color-caution-text);
  }
</style>
