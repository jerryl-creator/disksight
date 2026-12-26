<script lang="ts">
  // The corner messages of lib/notify.ts, in the app's colours (app.css).
  import { Toaster } from 'svelte-sonner';
  import { app } from '../lib/state.svelte';
  import { t } from '../lib/i18n';
  import Icon from './Icon.svelte';
</script>

<!-- Above the job tray while it shows. -->
<Toaster position="bottom-right" offset={{ bottom: app.jobs.length ? 82 : 18, right: 18 }} gap={10} closeButton containerAriaLabel={t('Messages')} closeButtonAriaLabel={t('Close')}>
  {#snippet successIcon()}<Icon name="CHECK_CIRCLE" size={18} color="var(--green)" />{/snippet}
  {#snippet warningIcon()}<Icon name="WARNING" size={18} color="var(--yellow)" />{/snippet}
  {#snippet errorIcon()}<Icon name="X_CIRCLE" size={18} color="var(--red)" />{/snippet}
  {#snippet closeIcon()}<Icon name="X" size={10} />{/snippet}
</Toaster>
