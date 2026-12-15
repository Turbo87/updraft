<script lang="ts">
  type Props = { text: string };

  let { text }: Props = $props();

  /** The odd parts are the indices of the symbols. */
  let parts = $derived(text.split(/(?<=\bV)(NE|RA|A|S)\b/));
</script>

<!-- A text with speed symbols such as VNE, as a flight manual prints them. -->
<!-- prettier-ignore -->
{#each parts as part, index (index)}{#if index % 2 === 1}<sub>{part}</sub>{:else}{part}{/if}{/each}

<style>
  /* The subscript does not change the height of the line. */
  sub {
    font-size: 0.75em;
    line-height: 0;
  }
</style>
