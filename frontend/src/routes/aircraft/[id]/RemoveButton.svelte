<script lang="ts">
  import Button from '#lib/Button.svelte';
  import ConfirmDialog from '#lib/ConfirmDialog.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    /** The text of the button and of the confirmation. */
    label: string;
    question: string;
    /** Says what the removal deletes. */
    description: string;
    /** Shows when `onRemove` rejects. */
    error: string;
    onRemove: () => Promise<void>;
  };

  let { label, question, description, error, onRemove }: Props = $props();

  let confirming = $state(false);
  let pending = $state(false);
  let failed = $state(false);

  function openConfirmation(): void {
    failed = false;
    confirming = true;
  }

  async function remove(): Promise<void> {
    pending = true;
    failed = false;
    try {
      await onRemove();
    } catch {
      failed = true;
    } finally {
      pending = false;
    }
  }
</script>

<!-- A button that asks before it removes something. -->
<Button size="large" variant="destructive-outline" onclick={openConfirmation}>{label}</Button>

<ConfirmDialog
  bind:open={confirming}
  title={question}
  {description}
  cancelLabel={m.cancel()}
  confirmLabel={label}
  {pending}
  error={failed ? error : undefined}
  onCancel={() => (confirming = false)}
  onConfirm={() => void remove()}
/>
