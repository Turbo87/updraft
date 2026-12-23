import type { UpdraftClient } from './client/index';
import type { InternalGpsStatus } from './client/internal-gps-status';

/**
 * Queries the state of the internal GPS now, and each time the pilot returns to the app.
 *
 * The pilot can change the location access in the Android settings while a page is open. The state is
 * `null` until the first answer. After a failed query, the last state stays.
 *
 * Call this function while a component initializes.
 */
export function queryInternalGps(client: UpdraftClient): {
  readonly current: InternalGpsStatus | null;
} {
  let status = $state.raw<InternalGpsStatus | null>(null);

  async function update(): Promise<void> {
    try {
      status = await client.getInternalGpsStatus();
    } catch (error) {
      console.error('Failed to query the internal GPS', error);
    }
  }

  function onvisibilitychange(): void {
    if (document.visibilityState === 'visible') void update();
  }

  $effect(() => {
    void update();
    document.addEventListener('visibilitychange', onvisibilitychange);
    return () => document.removeEventListener('visibilitychange', onvisibilitychange);
  });

  return {
    get current() {
      return status;
    },
  };
}
