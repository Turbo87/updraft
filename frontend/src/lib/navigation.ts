import type { Navigation } from '#lib/protocol/generated/Navigation.js';

import { m } from '#lib/paraglide/messages.js';
import { formatTrafficId } from '#lib/traffic-id.js';

export function navigationLabel(navigation: Pick<Navigation, 'target' | 'trafficName'>): string {
  switch (navigation.target.type) {
    case 'task':
      return m.task_heading();
    case 'waypoint':
      return navigation.target.name;
    case 'mapPosition':
      return m.navigation_map_position();
    case 'traffic':
      return navigation.trafficName ?? formatTrafficId(navigation.target.id);
  }
}
