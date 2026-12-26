import { invoke } from '@tauri-apps/api/core';

/**
 * Writes the errors of the page to the log of the app, because release builds on Android drop all
 * console messages.
 *
 * This covers `console.error()`, `console.warn()`, uncaught errors, and unhandled promise
 * rejections. Libraries also use the console: SvelteKit reports the errors of a page only there.
 */
export function logErrors(): void {
  for (let level of ['error', 'warn'] as const) {
    let print = console[level];
    console[level] = (...values: unknown[]) => {
      print(...values);
      void send(level, values);
    };
  }

  window.addEventListener('error', ({ error, message }) => {
    void send('error', ['Uncaught error:', error ?? message]);
  });
  window.addEventListener('unhandledrejection', ({ reason }) => {
    void send('error', ['Unhandled rejection:', reason]);
  });
}

async function send(level: 'error' | 'warn', values: unknown[]): Promise<void> {
  try {
    await invoke('log_frontend_error', { level, message: values.map(describe).join(' ') });
  } catch {
    // A report of this failure would call this function again.
  }
}

function describe(value: unknown): string {
  if (value instanceof Error) {
    let title = String(value);
    let stack = value.stack ?? '';
    // Chromium starts the stack with the title. WebKit leaves the title out.
    return stack.startsWith(title) ? stack : `${title}\n${stack}`.trimEnd();
  }
  if (typeof value !== 'object') return String(value);
  try {
    // Many commands reject with an object, for example `{ kind: 'driverStopped' }`.
    return JSON.stringify(value);
  } catch {
    return String(value);
  }
}
