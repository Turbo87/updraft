import type { RuleSet } from '#lib/protocol/generated/RuleSet.js';
import type { TaskRules } from '#lib/protocol/generated/TaskRules.js';

import { m } from '#lib/paraglide/messages.js';
import { formatMinimumTime } from './minimum-time.js';

/** The names of the default zones for a racing task. The order is that of the list. */
export const RACING_ZONE_NAMES: Record<Exclude<RuleSet, 'aat'>, string> = {
  racing: 'DAeC SWO',
  dmst: 'DMSt',
  fai: 'FAI',
  grandPrix: 'Grand Prix',
};

/**
 * The optional limits of a contest for the start and the finish, with their fields in the rules. A start or a
 * finish outside of a limit still counts.
 */
export const LIMIT_FIELDS = {
  maximumStartHeight: 'maximumStartHeightMeters',
  maximumStartSpeed: 'maximumStartSpeedMetersPerSecond',
  minimumFinishHeight: 'minimumFinishHeightMeters',
} as const satisfies Record<string, keyof TaskRules>;

export type TaskLimit = keyof typeof LIMIT_FIELDS;

/** Returns the type of the task with its default zones or its minimum time, such as `Racing · DMSt`. */
export function rulesText({ ruleSet, minimumMinutes }: TaskRules): string {
  if (ruleSet === 'aat') return `${m.task_aat()} · ${formatMinimumTime(minimumMinutes)}\u00a0h`;
  return `${m.task_racing()} · ${RACING_ZONE_NAMES[ruleSet]}`;
}
