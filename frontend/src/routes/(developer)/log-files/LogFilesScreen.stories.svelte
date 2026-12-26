<script module lang="ts">
  import type { LogFile } from '#lib/client/index.js';

  import { fn } from 'storybook/test';

  import preview from '../../../../.storybook/preview';
  import LogFilesScreen from './LogFilesScreen.svelte';

  const files = [
    { name: 'updraft.2026-12-26.log', date: Date.UTC(2026, 11, 26), size: 86_000 },
    { name: 'updraft.2026-12-25.log', date: Date.UTC(2026, 11, 25), size: 1_240_000 },
    { name: 'updraft.2026-12-23.log', date: Date.UTC(2026, 11, 23), size: 412_000 },
    { name: 'updraft.2026-12-20.log', date: Date.UTC(2026, 11, 20), size: 12_400 },
    { name: 'updraft.2026-12-19.log', date: Date.UTC(2026, 11, 19), size: 2_310_000 },
    { name: 'updraft.2026-12-13.log', date: Date.UTC(2026, 11, 13), size: 730_000 },
    { name: 'updraft.2026-12-12.log', date: Date.UTC(2026, 11, 12), size: 95_000 },
  ] satisfies LogFile[];

  const { Story } = preview.meta({
    title: 'Screens/Log files',
    component: LogFilesScreen,
    args: {
      files,
      listFailed: false,
      now: Date.UTC(2026, 11, 26, 16),
      android: true,
      locale: 'en-GB',
      onShare: fn(async () => {}),
    },
    parameters: { layout: 'fullscreen' },
  });
</script>

<Story name="Android" />
<Story name="Desktop" args={{ android: false }} />
<Story name="Loading" args={{ files: undefined }} />
<Story name="Load failure" args={{ files: undefined, listFailed: true }} />
<Story name="Empty" args={{ files: [] }} />
