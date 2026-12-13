<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';
  import { action } from 'storybook/actions';

  import Button from './Button.svelte';
  import SheetDialog from './SheetDialog.svelte';

  const onClose = action('onClose');

  const { Story } = defineMeta({
    title: 'Components/SheetDialog',
    component: SheetDialog,
    parameters: {
      layout: 'centered',
      docs: {
        description: {
          component:
            'Use this modal dialog to show the details and the actions of one item, such as a file. It blocks the page below it until it closes. The header shows the title, an optional description and icon, and a close button. Focus stays inside the dialog and returns to the previous element when the dialog closes. The close button, Escape, the system Back, and a tap on the scrim request a close through `onClose`, and the parent then closes the controlled dialog. The `dialog` layout always shows a centered dialog. The `adaptive` layout shows a bottom sheet in a window that is narrower than 48rem or lower than 36rem, and a centered dialog otherwise. The bottom sheet has a fixed height and no grabber, because it cannot be resized. Use `ResizableSheet` for details that stay next to the map and do not block it. Use `ConfirmDialog` to confirm one action.',
        },
      },
    },
  });
</script>

<script lang="ts">
  let open = $state(false);

  function close() {
    open = false;
    onClose();
  }
</script>

{#snippet content()}
  <Button variant="destructive-outline" size="large" style="width: 100%">Delete</Button>
{/snippet}

<Story name="Dialog" asChild>
  <Button onclick={() => (open = true)}>Show details</Button>
  <SheetDialog
    {open}
    title="Germany 2026.txt"
    description="Airspace"
    icon="i-mdi-file-outline"
    onClose={close}
  >
    {@render content()}
  </SheetDialog>
</Story>

<Story name="Adaptive" asChild>
  <Button onclick={() => (open = true)}>Show details</Button>
  <SheetDialog {open} title="12 Mar 2026, 14:05" layout="adaptive" onClose={close}>
    {@render content()}
  </SheetDialog>
</Story>
