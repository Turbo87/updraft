import type { AudioStatus } from './client/index.js';

import { m } from './paraglide/messages.js';

/** The reason capture ended without a pilot request. */
export function audioError(state: AudioStatus['state']): string | undefined {
  switch (state) {
    case 'permission':
      return m.audio_permission();
    case 'budget':
      return m.audio_budget();
    case 'reserve':
      return m.audio_reserve();
    case 'gap':
      return m.audio_gap();
    case 'failed':
      return m.audio_failed();
  }
}
