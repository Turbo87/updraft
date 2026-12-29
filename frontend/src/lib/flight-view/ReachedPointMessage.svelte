<!--
@component
Tells the pilot on the map which point of the task the glider reached.
-->

<script lang="ts">
  import type { SpeedUnit } from '#lib/protocol/generated/SpeedUnit.js';
  import type { ReachedPoint } from '#lib/task/progress.js';

  import { reachedPointText } from '#lib/task/progress.js';

  type Props = {
    /** Each new object is a new message, also for the same point. `null` hides the message. */
    point: ReachedPoint | null;
    speedUnit: SpeedUnit;
  };

  let { point, speedUnit }: Props = $props();
</script>

<!-- Screen readers announce a message reliably only when its region exists before it. -->
<p role="status">
  <!-- They also announce a message with the same text only when its element is new. -->
  {#key point}
    {#if point}<span>{reachedPointText(point, speedUnit)}</span>{/if}
  {/key}
</p>

<style>
  p {
    max-width: 100%;
    margin: 0;
  }

  span {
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
    font: 600 min(1.25rem, 24px) / 1.2 var(--font-ui);
    text-align: center;
    text-wrap: balance;
  }
</style>
