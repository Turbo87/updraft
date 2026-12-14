<script lang="ts">
  import { m } from '#lib/paraglide/messages.js';

  type Props = { value: string };

  let { value }: Props = $props();
</script>

<!-- A value from the aircraft database. The icon names the source, and assistive technology reads its
     name. -->
<span class="value">
  <span aria-hidden="true" class="i-mdi-text-box-search-outline icon"></span>
  <span><span class="sr-only">{m.aircraft_database_label()}:</span> {value}</span>
</span>

<style>
  .value {
    display: inline-flex;
    align-items: center;
    gap: 0.375em;
    min-width: 0;
  }

  .icon {
    flex: 0 0 auto;
    font-size: 1.25em;
  }
</style>
