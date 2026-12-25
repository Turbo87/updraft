import { execFileSync } from 'node:child_process';

import { paraglideVitePlugin } from '@inlang/paraglide-js';
import { storybookTest } from '@storybook/addon-vitest/vitest-plugin';
import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { playwright } from '@vitest/browser-playwright';
import { browserslistToTargets } from 'lightningcss';
import UnoCSS from 'unocss/vite';
import { defineConfig } from 'vitest/config';

const cssTargets = browserslistToTargets(['chrome 87', 'android 87', 'safari 14']);
const buildCommitSha = resolveBuildCommitSha();
const buildTimestamp = new Date().toISOString();

function resolveBuildCommitSha(): string | undefined {
  try {
    return execFileSync('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
  } catch {
    return undefined;
  }
}

export default defineConfig({
  define: {
    __BUILD_COMMIT_SHA__:
      buildCommitSha === undefined ? 'undefined' : JSON.stringify(buildCommitSha),
    __BUILD_TIMESTAMP__: JSON.stringify(buildTimestamp),
  },
  css: {
    transformer: 'lightningcss',
    lightningcss: {
      targets: cssTargets,
    },
  },
  build: {
    cssMinify: 'lightningcss',
  },
  optimizeDeps: {
    // This package contains a Vite worker import that breaks when prebundled.
    exclude: ['svelte-maplibre-gl'],
  },
  plugins: [
    UnoCSS(),
    paraglideVitePlugin({
      project: './project.inlang',
      outdir: './src/lib/paraglide',
      strategy: ['preferredLanguage', 'baseLocale'],
    }),
    sveltekit({
      compilerOptions: {
        // Force runes mode for the project, except for libraries. Can be removed in svelte 6.
        runes: ({ filename }) =>
          filename.split(/[/\\]/).includes('node_modules') ? undefined : true,
      },
      adapter: adapter({ fallback: 'index.html' }),
      // CI must fail on compiler warnings. `svelte-check --fail-on-warnings` does not cover
      // `.svelte.ts` modules, because `svelte-check` does not compile them.
      onwarn(warning, defaultHandler) {
        defaultHandler(warning);
        if (process.env.CI && !warning.filename?.split(/[/\\]/).includes('node_modules')) {
          throw new Error(warning.message);
        }
      },
    }),
  ],
  server: {
    host: process.env.TAURI_DEV_HOST,
  },
  test: {
    expect: { requireAssertions: true },
    projects: [
      {
        extends: './vite.config.ts',
        optimizeDeps: {
          include: ['@tauri-apps/api/mocks'],
        },
        test: {
          name: 'client',
          // The pages of parallel test files share the CPU. Then Chromium can draw no frame for more
          // than a second, which is the default timeout. Observers and scroll events wait for frames.
          expect: { poll: { timeout: 5_000 } },
          browser: {
            enabled: true,
            provider: playwright(),
            instances: [{ browser: 'chromium', headless: true }],
          },
          setupFiles: ['./src/hide-error-overlay.ts'],
          include: ['src/**/*.svelte.{test,spec}.{js,ts}'],
          exclude: ['src/lib/server/**'],
        },
      },

      // `storybookTest()` loads the complete Storybook configuration. The function delays this
      // until Vitest sets up the project, because a test that imports this file must not load
      // Storybook. Loaded in a test worker, Storybook breaks the assertion count of the test.
      async () => ({
        extends: './vite.config.ts',
        plugins: [await storybookTest()],
        test: {
          name: 'storybook',
          browser: {
            enabled: true,
            provider: playwright(),
            instances: [{ browser: 'chromium', headless: true }],
          },
        },
      }),

      {
        extends: './vite.config.ts',
        test: {
          name: 'server',
          environment: 'node',
          include: ['src/**/*.{test,spec}.{js,ts}'],
          exclude: ['src/**/*.svelte.{test,spec}.{js,ts}'],
        },
      },
    ],
  },
});
