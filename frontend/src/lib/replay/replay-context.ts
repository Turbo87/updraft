import type { ReplayStore } from '#lib/stores/replay.svelte.js';

import { getContext, setContext } from 'svelte';

const KEY = Symbol('replay');

/** Lets every screen show that a replay is active. */
export function setReplayContext(replay: ReplayStore): void {
  setContext(KEY, replay);
}

/** Returns `undefined` outside the app layout, for example in Storybook. */
export function getReplayContext(): ReplayStore | undefined {
  return getContext(KEY);
}
