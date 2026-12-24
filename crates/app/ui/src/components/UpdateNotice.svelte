<script lang="ts">
  // A newer version is out: opens the download page in the browser.
  import { api } from '../lib/api';
  import { t, tf } from '../lib/i18n';
  import Icon from './Icon.svelte';

  let { version }: { version: string } = $props();
  /** The page's address, when no browser could be opened. */
  let address = $state<string | null>(null);

  async function open() {
    try {
      await api.updateOpen();
    } catch (e) {
      address = String(e);
    }
  }
</script>

<button class="small" onclick={open} title={t('Opens the download page in your browser')}>
  <Icon name="SPARKLE" size={14} /> {tf('{} is available', version)}
</button>
{#if address}<span class="xsmall weak">{t('Open this page in your browser:')} <span class="address">{address}</span></span>{/if}

<style>
  button {
    width: 100%;
    justify-content: center;
    color: var(--accent);
    background: var(--accent-soft);
    border-color: color-mix(in srgb, var(--accent) 40%, transparent);
  }
  .address {
    user-select: text;
    overflow-wrap: anywhere;
  }
</style>
