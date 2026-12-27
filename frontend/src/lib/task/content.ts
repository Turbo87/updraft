import type { Task } from '#lib/protocol/generated/Task.js';

import { targetsMatch } from '#lib/navigation-target.js';
import { zonesMatch } from './zones.js';

type Content = Pick<Task, 'points' | 'rules'>;

/**
 * Tells whether two tasks have the same rules and the same points with the same zones of their own. The IDs of
 * the points do not count.
 *
 * `targetsMatch()` and `zonesMatch()` have a tolerance, because a value can get a rounding error on its way
 * through the core.
 */
export function contentMatches(a: Content, b: Content): boolean {
  return (
    a.rules.ruleSet === b.rules.ruleSet &&
    a.rules.minimumMinutes === b.rules.minimumMinutes &&
    a.points.length === b.points.length &&
    a.points.every(({ target, zone }, index) => {
      let other = b.points[index];
      return targetsMatch(target, other.target) && zonesMatch(zone, other.zone);
    })
  );
}
