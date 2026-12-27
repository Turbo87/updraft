<script module lang="ts">
  import preview from '../../.storybook/preview';
  import InlineChoiceGroup from './InlineChoiceGroup.svelte';

  const altitudeOptions = [
    { value: 'm', label: 'm' },
    { value: 'ft', label: 'ft' },
  ] as const;
  const verticalSpeedOptions = [
    { value: 'm/s', label: 'm/s' },
    { value: 'kt', label: 'kt' },
    { value: 'ft/min', label: 'ft/min' },
  ] as const;

  const { Story } = preview.meta({
    title: 'Components/InlineChoiceGroup',
    component: InlineChoiceGroup,
    parameters: {
      layout: 'centered',
      docs: {
        description: {
          component:
            'Use an inline choice group for one decision with two or three short options, or with four options that have a drawing. Each option has the same width and is a 48-pixel target. The highlighted border indicates the selected option without adding content or changing its dimensions. The group keeps native radio semantics and exposes a visible focus ring. With `legendPosition="beside"`, the group is a row of a page, and `drawing` shows a drawing above each label. Use `RadioList` when labels need more horizontal space. The component is controlled through `value` and `onChange`.',
        },
      },
    },
  });
</script>

<script lang="ts">
  let altitude = $state<'m' | 'ft'>('m');
  let verticalSpeed = $state<'m/s' | 'kt' | 'ft/min'>('m/s');
</script>

<Story name="Two choices" asChild>
  <InlineChoiceGroup
    name="altitude"
    legend="Altitude"
    options={altitudeOptions}
    value={altitude}
    onChange={(value) => (altitude = value)}
  />
</Story>

<Story name="Three choices" asChild>
  <InlineChoiceGroup
    name="vertical-speed"
    legend="Vertical speed"
    options={verticalSpeedOptions}
    value={verticalSpeed}
    onChange={(value) => (verticalSpeed = value)}
  />
</Story>

<Story name="Legend beside the choices" asChild>
  <InlineChoiceGroup
    name="altitude-row"
    legend="Altitude"
    legendPosition="beside"
    options={altitudeOptions}
    value={altitude}
    onChange={(value) => (altitude = value)}
  />
</Story>

<Story name="Drawings" asChild>
  <InlineChoiceGroup
    name="altitude-drawings"
    legend="Altitude"
    options={altitudeOptions}
    value={altitude}
    onChange={(value) => (altitude = value)}
  >
    {#snippet drawing(unit)}
      <svg viewBox="0 0 24 24" fill="currentcolor" aria-hidden="true">
        <path d={unit === 'm' ? 'M12 4 20 20H4Z' : 'M4 4h16v16H4Z'} />
      </svg>
    {/snippet}
  </InlineChoiceGroup>
</Story>
