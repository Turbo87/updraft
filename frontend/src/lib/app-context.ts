import type { AppState } from '#lib/app-state.svelte.js';

import { createContext } from 'svelte';

export const [getAppContext, setAppContext] = createContext<AppState>();
