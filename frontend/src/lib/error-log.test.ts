import { afterEach, beforeEach, expect, it, vi } from 'vitest';

import { logErrors } from './error-log';

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke }));

const print = { error: vi.fn(), warn: vi.fn() };

beforeEach(() => {
  vi.resetAllMocks();
  mocks.invoke.mockResolvedValue(undefined);
  vi.stubGlobal('window', new EventTarget());
  vi.stubGlobal('console', { ...print });
  logErrors();
});

afterEach(() => vi.unstubAllGlobals());

function fire(type: string, properties: object) {
  window.dispatchEvent(Object.assign(new Event(type), properties));
}

/** Returns an error as WebKit creates it. Its stack does not contain the message. */
function webkitError(message: string): Error {
  return Object.assign(new TypeError(message), { stack: 'load@app.js:1:2' });
}

it('sends console errors and warnings, and still prints them', () => {
  let error = { kind: 'driverStopped' };
  console.error('Failed to quit', error);
  console.warn('Could not save the task', 'The mode has ended');

  expect(print.error.mock.calls).toEqual([['Failed to quit', error]]);
  expect(print.warn.mock.calls).toEqual([['Could not save the task', 'The mode has ended']]);
  expect(mocks.invoke.mock.calls).toEqual([
    ['log_frontend_error', { level: 'error', message: 'Failed to quit {"kind":"driverStopped"}' }],
    [
      'log_frontend_error',
      { level: 'warn', message: 'Could not save the task The mode has ended' },
    ],
  ]);
});

it('sends uncaught errors and unhandled rejections', () => {
  fire('error', { message: 'Uncaught TypeError: first', error: webkitError('first') });
  // The browser gives no error object for some errors, for example for those of a worker.
  fire('error', { message: 'Script error.', error: null });
  fire('unhandledrejection', { reason: webkitError('second') });
  fire('unhandledrejection', { reason: undefined });

  expect(mocks.invoke.mock.calls.map(([, args]) => args)).toEqual([
    { level: 'error', message: 'Uncaught error: TypeError: first\nload@app.js:1:2' },
    { level: 'error', message: 'Uncaught error: Script error.' },
    { level: 'error', message: 'Unhandled rejection: TypeError: second\nload@app.js:1:2' },
    { level: 'error', message: 'Unhandled rejection: undefined' },
  ]);
});

it('does not repeat the message of an error whose stack contains it', () => {
  let error = Object.assign(new Error('test'), { stack: 'Error: test\n    at app.js:1:2' });
  console.error(error);

  let args = { level: 'error', message: 'Error: test\n    at app.js:1:2' };
  expect(mocks.invoke).toHaveBeenCalledExactlyOnceWith('log_frontend_error', args);
});

it('sends only the title of an error without a stack', () => {
  console.error(Object.assign(new Error('test'), { stack: undefined }));

  let args = { level: 'error', message: 'Error: test' };
  expect(mocks.invoke).toHaveBeenCalledExactlyOnceWith('log_frontend_error', args);
});

it('sends a text for a value that has no JSON form', () => {
  let value: Record<string, unknown> = {};
  value.self = value;
  console.warn('Failed', value);

  let args = { level: 'warn', message: 'Failed [object Object]' };
  expect(mocks.invoke).toHaveBeenCalledExactlyOnceWith('log_frontend_error', args);
});

it('does not report a failed log command', async () => {
  mocks.invoke.mockRejectedValue(new Error('IPC failed'));
  console.error('test');
  await new Promise((resolve) => setTimeout(resolve));

  expect(mocks.invoke).toHaveBeenCalledOnce();
  expect(print.error).toHaveBeenCalledOnce();
});
