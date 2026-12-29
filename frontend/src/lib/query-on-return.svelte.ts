/**
 * Runs `query` now, and each time the pilot returns to the app.
 *
 * The pilot can change a permission or the location access in the Android settings while a page is
 * open. The result is `null` until the first answer. After a failed query, the last result stays.
 *
 * Call this function while a component initializes.
 */
export function queryOnReturn<T>(query: () => Promise<T>): {
  readonly current: T | null;
  /** Runs the query again. */
  refresh(): Promise<void>;
} {
  let result = $state.raw<T | null>(null);

  async function refresh(): Promise<void> {
    try {
      result = await query();
    } catch {
      // The command logs its failure.
    }
  }

  function onvisibilitychange(): void {
    if (document.visibilityState === 'visible') void refresh();
  }

  $effect(() => {
    void refresh();
    document.addEventListener('visibilitychange', onvisibilitychange);
    return () => document.removeEventListener('visibilitychange', onvisibilitychange);
  });

  return {
    get current() {
      return result;
    },
    refresh,
  };
}
