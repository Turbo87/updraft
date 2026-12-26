import { afterEach, expect, it, vi } from 'vitest';

import { init } from './hooks.client';

const mocks = vi.hoisted(() => ({ logErrors: vi.fn() }));
vi.mock('#lib/error-log.js', () => ({ logErrors: mocks.logErrors }));

afterEach(() => {
  vi.unstubAllGlobals();
  mocks.logErrors.mockReset();
});

it('writes errors to the log in the app', () => {
  vi.stubGlobal('window', { __TAURI_INTERNALS__: {} });
  init();
  expect(mocks.logErrors).toHaveBeenCalledOnce();
});

it('does not write errors to the log in a browser', () => {
  vi.stubGlobal('window', {});
  init();
  expect(mocks.logErrors).not.toHaveBeenCalled();
});
