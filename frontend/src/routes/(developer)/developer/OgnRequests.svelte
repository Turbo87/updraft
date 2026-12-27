<!--
@component
Shows whether the requests for WeGlide Live traffic work. Without traffic on the map, this tells a
failure from a pause and from an area without gliders.
-->
<script lang="ts">
  import type { OgnStatus } from '#lib/client/index.js';

  import { onMount } from 'svelte';

  import { formatAge } from '#lib/age.js';
  import Card from '#lib/Card.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = { status: OgnStatus };

  let { status }: Props = $props();

  let now = $state(Date.now());

  const { state: requests, lastSuccess } = $derived(status);
  const age = $derived(lastSuccess && formatLastAge(lastSuccess.unixMilliseconds));

  onMount(() => {
    let clock = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(clock);
  });

  function formatLastAge(unixMilliseconds: number): string {
    // A response can arrive after the last tick of the clock.
    return formatAge(Math.max(0, now - unixMilliseconds) / 1000);
  }

  function stateText(): string {
    switch (requests.type) {
      case 'paused':
        return {
          disabled: m.ogn_requests_disabled(),
          noNetwork: m.ogn_requests_no_network(),
          noArea: m.ogn_requests_no_area(),
        }[requests.reason];
      case 'waiting':
        return m.ogn_requests_waiting();
      case 'working':
        return m.ogn_requests_working();
      case 'failing':
        return m.ogn_requests_failing();
    }
  }
</script>

<Card>
  <dl>
    <div>
      <dt>{m.state_label()}</dt>
      <dd>{stateText()}</dd>
    </div>
    <div>
      <dt>{m.ogn_last_response_label()}</dt>
      <dd class="numeric">{age ?? '–'}</dd>
    </div>
    <div>
      <dt>{m.ogn_reports_label()}</dt>
      <dd class="numeric">{lastSuccess?.reports ?? '–'}</dd>
    </div>
    {#if requests.type === 'failing'}
      <div>
        <dt>{m.ogn_error_label()}</dt>
        <dd class="error" lang="en">{requests.error}</dd>
      </div>
    {/if}
  </dl>
</Card>

<style>
  dl {
    margin: 0;
  }

  dl > div {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    min-height: var(--target-min);
    padding: var(--space-2) var(--space-5);
  }

  dl > div + div {
    border-block-start: 1px solid var(--color-separator);
  }

  dt {
    flex: 0 0 auto;
    font: var(--text-row-label);
  }

  dd {
    min-width: 0;
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-row-detail);
    text-align: end;
    overflow-wrap: anywhere;
  }

  .numeric {
    color: var(--color-value-text);
    font-family: var(--font-numeric);
    font-variant-numeric: tabular-nums;
  }

  .error {
    color: var(--color-error-text);
  }
</style>
