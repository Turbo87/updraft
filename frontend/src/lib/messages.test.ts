import { readdirSync, readFileSync } from 'node:fs';
import { join, relative } from 'node:path';

import { expect, it } from 'vitest';

import settings from '../../project.inlang/settings.json';

const frontendRoot = join(import.meta.dirname, '../..');
const sourceRoot = join(frontendRoot, 'src');

function readSourceFiles(): Map<string, string> {
  let files = new Map<string, string>();
  for (let entry of readdirSync(sourceRoot, { recursive: true, withFileTypes: true })) {
    let path = join(entry.parentPath, entry.name);
    if (!entry.isFile() || !/\.(svelte|ts|js)$/.test(entry.name)) continue;
    if (path.includes('/lib/paraglide/')) continue;
    files.set(relative(sourceRoot, path), readFileSync(path, 'utf8'));
  }
  return files;
}

function readMessageKeys(locale: string): string[] {
  let path = settings['plugin.inlang.messageFormat'].pathPattern.replace('{locale}', locale);
  let messages = JSON.parse(readFileSync(join(frontendRoot, path), 'utf8'));
  return Object.keys(messages).filter((key) => !key.startsWith('$'));
}

const sourceFiles = readSourceFiles();

// These tests check that the source code uses every message in the message file of each
// locale. Removed UI code can otherwise leave its messages behind. A locale gets its own
// test, because a change can remove a message from one locale and forget another.
//
// The tests find message uses by their `m.<key>` text in the `src` files. They skip the
// generated Paraglide output. Uses in tests and stories count as uses.
//
// Text search cannot resolve a computed key in square brackets on `m`. A separate test
// rejects computed keys, so the other tests do not guess which messages they use. The
// search also reads comments, so this comment does not show the bracket form.
//
// `@inlang/cli check --unused-messages` has the same purpose, but version 3.9.1 does not
// work for this codebase. Its analysis treats normal code as possible message access, for
// example `bounds.top`, `window`, `setTimeout()` calls and local variables named `m`. It
// also cannot read `.mdx` files. It then marks the result as incomplete, reports no unused
// messages and exits with status 0, so CI would not fail.
it('does not use computed message keys', () => {
  let computedKeyUses: string[] = [];
  for (let [path, source] of sourceFiles) {
    for (let match of source.matchAll(/\bm\[/g)) {
      let line = source.slice(0, match.index).split('\n').length;
      computedKeyUses.push(`${path}:${line}`);
    }
  }
  expect(computedKeyUses).toEqual([]);
});

it.each(settings.locales)('uses every `%s` message', (locale) => {
  let usedKeys = new Set<string>();
  for (let source of sourceFiles.values()) {
    for (let [, key] of source.matchAll(/\bm\.(\w+)/g)) usedKeys.add(key);
  }
  expect(readMessageKeys(locale).filter((key) => !usedKeys.has(key))).toEqual([]);
});
