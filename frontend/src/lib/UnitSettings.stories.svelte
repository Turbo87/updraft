<script module lang="ts">
  import preview from '../../.storybook/preview';
  import UnitSettings from './UnitSettings.svelte';

  const { Story } = preview.meta({
    title: 'Components/UnitSettings',
    component: UnitSettings,
    parameters: {
      layout: 'centered',
      docs: {
        description: {
          component:
            'Use unit settings to choose altitude, distance, speed, and vertical-speed units. Each inline group keeps its complete option set visible and reports a complete `UnitSettings` value when the selection changes. The component remains controlled through `units` and `onUnitsChange`.',
        },
      },
    },
  });
</script>

<Story
  name="Metric"
  args={{
    units: {
      altitude: 'm',
      distance: 'km',
      speed: 'km/h',
      verticalSpeed: 'm/s',
      mass: 'kg',
      wingLoading: 'kg/m²',
      volume: 'L',
      centerOfGravity: 'mm',
    },
    onUnitsChange: () => {},
  }}
/>

<Story
  name="Aviation"
  args={{
    units: {
      altitude: 'ft',
      distance: 'nm',
      speed: 'kt',
      verticalSpeed: 'ft/min',
      mass: 'lb',
      wingLoading: 'lb/ft²',
      volume: 'US gal',
      centerOfGravity: 'in',
    },
    onUnitsChange: () => {},
  }}
/>
