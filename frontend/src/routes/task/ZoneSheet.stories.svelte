<script module lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { Zone } from '#lib/protocol/generated/Zone.js';

  import { DAEC_KEYHOLE, RACING_ZONES, zoneFixture } from '#lib/task/zones.fixture.js';
  import preview from '../../../.storybook/preview';
  import { AACHEN, MARBURG, PADERBORN, taskFixture } from './task.fixture';
  import ZoneSheet from './ZoneSheet.svelte';

  const { Story } = preview.meta({
    title: 'Components/ZoneSheet',
    component: ZoneSheet,
    render: template,
    args: {
      ...zoneProps(1),
      zones: RACING_ZONES,
      size: 'full',
      onCoveredArea: () => {},
      onFocus: () => {},
      onReset: () => {},
      onBack: () => {},
      onClose: () => {},
    },
  });

  /** Returns the properties for a point with this zone, or with the zone of the rules. */
  function zoneProps(id: number, zone?: Zone) {
    let { task, taskEditor } = taskFixture([AACHEN, MARBURG, PADERBORN]);
    task.points[id].zone = zone;
    return { id, taskEditor };
  }

  const areaZones = { ...RACING_ZONES, turnpoint: zoneFixture({ r1Meters: 20_000 }) };

  function areaProps() {
    let rules = { ruleSet: 'aat', minimumMinutes: 180 } as const;
    let { task, taskEditor } = taskFixture([AACHEN, MARBURG, PADERBORN], { rules });
    task.points[1].zone = zoneFixture({ r1Meters: 30_000, a1Degrees: 45 });
    return { id: 1, taskEditor, zones: areaZones };
  }

  const custom: Zone = { ...DAEC_KEYHOLE, a1Degrees: 50, style: 'fixed', a12Degrees: 210 };
</script>

{#snippet template(args: ComponentProps<typeof ZoneSheet>)}
  <div class="map-placeholder"><ZoneSheet {...args} /></div>
{/snippet}

<Story name="Cylinder" args={zoneProps(2)} />
<Story name="Line" args={zoneProps(0)} />
<Story name="Keyhole" />
<Story
  name="Keyhole without an outer limit"
  args={zoneProps(1, { ...DAEC_KEYHOLE, r1Meters: null })}
/>
<Story name="Custom" args={zoneProps(1, custom)} />
<Story name="Sector of an AAT" args={areaProps()} />

<style>
  .map-placeholder {
    position: relative;
    height: 44rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
