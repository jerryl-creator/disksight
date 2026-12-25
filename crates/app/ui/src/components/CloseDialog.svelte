<script lang="ts">
  // Asked when the window is closed while something is running.
  import { api } from '../lib/api';
  import { app } from '../lib/state.svelte';
  import { t } from '../lib/i18n';
  import Dialog from './Dialog.svelte';
  import Icon from './Icon.svelte';

  let stopping = $state(false);
  let slow = $state(false);

  function stop() {
    stopping = true;
    api.closeApp(false);
    // A drive that no longer answers can hold a job up for minutes.
    setTimeout(() => (slow = true), 20000);
  }
</script>

<Dialog width={480} onclose={() => !stopping && (app.closing = null)}>
  <h2><Icon name="WARNING" size={22} color="var(--yellow)" /> {t('Still running')}</h2>
  <ul>
    {#each app.closing ?? [] as j}<li>{j}</li>{/each}
  </ul>
  <p class="weak">
    {t('Closing stops this first: test files are deleted and progress is saved. A partition change is finished, not cut off.')}
  </p>
  {#if slow}<p class="weak">{t('This takes longer than usual: the drive may not be answering.')}</p>{/if}
  <div class="row">
    {#if stopping}
      <span class="weak">{t('Stopping…')}</span>
      {#if slow}<button onclick={() => api.closeApp(true)}>{t('Close without waiting')}</button>{/if}
    {:else}
      <button onclick={() => (app.closing = null)}>{t('Keep running')}</button>
      <button class="primary" onclick={stop}>{t('Stop and close')}</button>
    {/if}
  </div>
</Dialog>

<style>
  h2 {
    display: flex;
    gap: 10px;
    align-items: center;
    margin: 0 0 6px;
    font-size: 19px;
  }
  ul {
    margin: 12px 0;
    padding-left: 20px;
  }
  .row {
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: 8px;
    margin-top: 14px;
  }
</style>
