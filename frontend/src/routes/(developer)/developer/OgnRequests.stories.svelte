<script module lang="ts">
  import preview from '../../../../.storybook/preview';
  import OgnRequests from './OgnRequests.svelte';

  const lastSuccess = { unixMilliseconds: Date.now() - 2_000, reports: 142 };

  const { Story } = preview.meta({
    title: 'Developer/WeGlide Live requests',
    component: OgnRequests,
    args: { status: { state: { type: 'working' }, lastSuccess } },
  });
</script>

<Story name="Working" />
<Story name="Waiting" args={{ status: { state: { type: 'waiting' }, lastSuccess: null } }} />
<Story
  name="No network"
  args={{ status: { state: { type: 'paused', reason: 'noNetwork' }, lastSuccess } }}
/>
<Story
  name="Failing"
  args={{
    status: {
      state: {
        type: 'failing',
        error:
          'error sending request: client error (Connect): dns error: failed to lookup address information: No address associated with hostname',
      },
      lastSuccess,
    },
  }}
/>
