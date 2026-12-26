<script lang="ts">
  import { healthIcon, healthText } from '../lib/health';
  // Top of the middle pane: the drive with its health, the drive's pages,
  // and the page's sub-pages.
  import type { Drive } from '../lib/api';
  import { app, PAGES, SUBS, title, type Tab } from '../lib/state.svelte';
  import { human, statusColor } from '../lib/format';
  import { t } from '../lib/i18n';
  import Icon from './Icon.svelte';

  let { drive, tab }: { drive: Drive; tab: Tab } = $props();
  const h = $derived(app.health[drive.name]);
  const subs = $derived(SUBS[tab] ?? []);
  const cur = $derived(app.subOf(tab));
  const meta = $derived(`${drive.name} · ${human(drive.size)} · ${drive.kind}${drive.bus ? ` · ${drive.bus}` : ''}`);
</script>

<header>
  <div class="who">
    <h1 class="ell" title={title(drive)}>{title(drive)}</h1>
    {#if typeof h === 'object'}
      <span class="state"><span class="dot" style:--c={statusColor(h.status)}></span>{h.status_text}</span>
    {:else if h}
      <span class="pill" title={h}><Icon name={healthIcon(h)} size={11} /> {healthText(h)}</span>
    {:else}
      <span class="pill"><span class="spin tiny"></span> {t('Reading health…')}</span>
    {/if}
    {#if drive.is_system}<span class="pill" style:--c="var(--accent)">{t('system')}</span>{/if}
    <span class="weak small ell meta" title={meta}>{meta}</span>
    <span class="grow"></span>
    {#if app.hasInspector}<button class="ghost small" class:on={app.inspecting} aria-pressed={app.inspecting} title={t('Details')} onclick={() => app.toggleInspector()}><Icon name="SIDEBAR_SIMPLE" size={15} /></button>{/if}
  </div>
  <div class="tabs" role="tablist">
    {#each PAGES as [id, , label]}
      <button role="tab" aria-selected={tab === id} class:on={tab === id} onclick={() => app.open(id)}>{t(label)}</button>
    {/each}
  </div>
  {#if subs.length}
    <div class="subs" role="tablist">
      {#each subs as [id, , label]}
        <button role="tab" aria-selected={cur === id} class="chip" class:on={cur === id} onclick={() => app.open(tab, id)}>{t(label)}</button>
      {/each}
    </div>
  {/if}
</header>

<style>
  header {
    flex: none;
    padding: 12px 22px 0;
    border-bottom: 1px solid var(--line);
    background: var(--bg);
  }
  .who {
    display: flex;
    align-items: center;
    gap: 9px;
    min-width: 0;
    white-space: nowrap;
  }
  .who > :global(*) {
    flex: none;
  }
  .state {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-weight: 600;
  }
  .who .meta {
    font-family: var(--mono);
    flex: 0 1 auto;
  }
  .who .grow {
    flex: 1 1 0;
  }
  h1 {
    font-size: var(--fs-xl);
    font-weight: 650;
    max-width: 340px;
  }
  .who > h1 {
    flex: 0 1 auto;
    min-width: 90px;
  }
  .tiny {
    width: 9px;
    height: 9px;
    border-width: 1.5px;
  }
  .on:not(.chip) {
    color: var(--accent);
  }
  .tabs {
    display: flex;
    gap: 22px;
    margin-top: 6px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .tabs button {
    background: none;
    border: none;
    border-radius: 0;
    color: var(--weak);
    padding: 7px 0 9px;
    border-bottom: 2px solid transparent;
  }
  .tabs button:hover {
    color: var(--text);
  }
  .tabs button.on {
    color: var(--text);
    font-weight: 600;
    border-bottom-color: var(--accent);
  }
  .subs {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    padding: 8px 0;
    border-top: 1px solid var(--line);
  }
  .subs .chip {
    border-color: transparent;
  }
  .subs .chip:not(.on) {
    color: var(--weak);
  }
</style>
