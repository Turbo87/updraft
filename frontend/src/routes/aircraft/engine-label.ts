import type { Engine } from '#lib/protocol/generated/Engine.js';
import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

import { m } from '#lib/paraglide/messages.js';
import { formatDisplayQuantity, volumeQuantity } from '#lib/quantity.js';

/** Returns the name of the engine. `null` means that it is not known. */
export function engineLabel(engine: Engine | null): string {
  switch (engine?.type) {
    case 'none':
      return m.engine_none();
    case 'sustainer':
      return {
        petrol: m.engine_sustainer_petrol,
        electric: m.engine_sustainer_electric,
        jet: m.engine_sustainer_jet,
      }[engine.drive]();
    case 'selfLaunch':
      return {
        petrol: m.engine_self_launch_petrol,
        electric: m.engine_self_launch_electric,
        jet: m.engine_self_launch_jet,
      }[engine.drive]();
    case undefined:
      return m.engine_unknown();
  }
}

/** Returns whether the engine burns fuel. An engine that is not known counts as no engine. */
export function needsFuel(engine: Engine | null): boolean {
  return engine !== null && engine.type !== 'none' && engine.drive !== 'electric';
}

/** Returns the engine with the known fuel capacity, for example "Sustainer, petrol, 16 L". */
export function engineSummary(
  { engine, fuel }: Pick<PublishedAircraft, 'engine' | 'fuel'>,
  units: UnitSettings,
): string {
  let label = engineLabel(engine);
  if (!needsFuel(engine) || fuel.capacityLiters === null) return label;
  let quantity = volumeQuantity(units.volume);
  let capacity = formatDisplayQuantity(fuel.capacityLiters, quantity);
  return `${label}, ${capacity}\u00a0${quantity.unit}`;
}
