<script lang="ts">
  // Theme and language, from the gear in the top bar.
  import { api } from '../lib/api';
  import { app } from '../lib/state.svelte';
  import { t, tf } from '../lib/i18n';
  import { update } from '../lib/update.svelte';
  import { Popover } from 'bits-ui';
  import Icon from './Icon.svelte';

  const THEMES = ['instrument', 'aurora', 'midnight', 'graphite', 'ocean', 'forest', 'ember', 'frost', 'sand', 'mint', 'paper', 'high-contrast'];
  const label = (s: string) => s.replace(/-/g, ' ').replace(/^./, (c) => c.toUpperCase());

  let adminErr = $state<string | null>(null);
  async function setAdminStart(on: boolean) {
    const info = app.info;
    if (!info) return;
    adminErr = null;
    const before = info.settings.admin_start ?? 'off';
    info.settings.admin_start = on ? 'on' : 'off';
    try {
      await api.setSetting('admin_start', info.settings.admin_start);
    } catch (e) {
      info.settings.admin_start = before;
      adminErr = String(e);
    }
  }
</script>

<Popover.Root bind:open={app.settingsOpen}>
  <Popover.Trigger>
    {#snippet child({ props })}
      <button {...props} class="ghost gear" class:on={app.settingsOpen}><Icon name="GEAR_SIX" size={16} /> {t('Settings')}</button>
    {/snippet}
  </Popover.Trigger>
  <Popover.Portal>
    <Popover.Content side="top" align="start" sideOffset={8} collisionPadding={8} aria-label={t('Settings')}>
      {#snippet child({ props, wrapperProps })}
        <div {...wrapperProps}>
          <div {...props} class="pop">
            <span class="label"><Icon name="PALETTE" size={12} /> {t('Theme')}</span>
            <div class="themes">
              {#each THEMES as th}
                <button class="swatch" class:on={app.theme === th} aria-pressed={app.theme === th} data-theme={th} title={label(th)} onclick={() => app.setTheme(th)}>
                  <span class="chip-bg"><i style:background="var(--accent)"></i><i style:background="var(--cat-1)"></i></span>
                  <span class="small">{label(th)}</span>
                </button>
              {/each}
            </div>

            <span class="label">{t('Language')}</span>
            <div class="langs">
              {#each app.info?.langs ?? [] as [code, name]}
                <button class="chip" class:on={app.info?.lang === code} aria-pressed={app.info?.lang === code} onclick={() => app.setLanguage(code)}>{name}</button>
              {/each}
            </div>

            <span class="label">{t('Administrator')}</span>
            <label class="row nowrap small"><input type="checkbox" bind:checked={() => app.info?.settings.admin_start === 'on', setAdminStart} /> {t('Always start as administrator')}</label>
            <p class="weak xsmall">{t('Your system still asks for permission each time. If you decline, DiskSight opens as a normal user.')}</p>
            {#if adminErr}<p class="xsmall err" role="alert">{tf('Could not save the setting: {}', adminErr)}</p>{/if}

            <span class="label">{t('Updates')}</span>
            <label class="row nowrap small"><input type="checkbox" checked={update.on} onchange={(e) => update.set(e.currentTarget.checked)} /> {t('Tell me about new versions')}</label>
            <p class="weak xsmall">{t('Asks GitHub for the latest version number, at most once a day. Nothing about your drives is sent, and nothing is installed.')}</p>

            <p class="weak xsmall ver">DiskSight {app.info?.version}</p>
          </div>
        </div>
      {/snippet}
    </Popover.Content>
  </Popover.Portal>
</Popover.Root>

<style>
  .gear {
    width: 100%;
    justify-content: flex-start;
  }
  .gear.on {
    color: var(--accent);
    background: var(--accent-soft);
  }
  .pop {
    z-index: 40;
    outline: none;
    width: 440px;
    /* Never taller than the room above the button. */
    max-height: var(--bits-popover-content-available-height);
    overflow-y: auto;
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-pop);
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    animation: pop 0.14s var(--ease);
  }
  @keyframes pop {
    from {
      opacity: 0;
      transform: translateY(4px);
    }
  }
  .themes {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }
  /* Each swatch is drawn in its own theme's colours. */
  .swatch {
    background: var(--bg);
    color: var(--text);
    border-color: var(--border);
    justify-content: flex-start;
    padding: 6px 8px;
  }
  .swatch.on {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .chip-bg {
    display: inline-flex;
    gap: 2px;
    padding: 3px;
    border-radius: var(--radius);
    background: var(--card);
  }
  .chip-bg i {
    width: 10px;
    height: 10px;
  }
  .langs {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .err {
    color: var(--red);
  }
  .ver {
    text-align: right;
  }
</style>
