<script lang="ts">
  import { healthIcon, healthText } from '../lib/health';
  // The left pane: every drive with its health and fill, the places that
  // aren't one drive, then settings and who is running the app.
  import { app, title, usage } from '../lib/state.svelte';
  import { fillColor, human, statusColor } from '../lib/format';
  import { t } from '../lib/i18n';
  import Icon from './Icon.svelte';
  import SettingsMenu from './SettingsMenu.svelte';
  import AdminButton from './AdminButton.svelte';
  import UpdateNotice from './UpdateNotice.svelte';
  import { update } from '../lib/update.svelte';

  const statusOf = (name: string) => {
    const h = app.health[name];
    return typeof h === 'object' ? h.status : undefined;
  };
</script>

<nav class="rail">
  <div class="logo">
    <span class="mark"><Icon name="HARD_DRIVES" size={16} color="var(--on-accent)" /></span>
    <strong>DiskSight</strong>
  </div>
  <button class="find" onclick={() => (app.paletteOpen = true)}><Icon name="MAGNIFYING_GLASS" size={14} /> {t('Search')}<span class="grow"></span><kbd>Ctrl K</kbd></button>

  <div class="head">
    <span class="label">{t('Drives')}</span>
    <button class="plain" title={t('Refresh')} onclick={() => app.refresh()}><Icon name="ARROW_CLOCKWISE" size={13} /></button>
  </div>
  <div class="drives scroll">
    {#each app.drives as d, i (d.name)}
      {@const u = usage(d)}
      {@const on = app.place === 'drive' && app.sel === i}
      <button class="drive" class:on onclick={() => app.pickDrive(i)} aria-current={on ? 'page' : undefined} title={`${title(d)}\n${healthText(app.health[d.name])}`}>
        <span class="ico"><Icon name={d.removable ? 'USB' : 'HARD_DRIVE'} size={17} /></span>
        <span class="text">
          <span class="row nowrap">
            <span class="name ell">{title(d)}</span>
            {#if statusOf(d.name) === 'warning' || statusOf(d.name) === 'failing'}
              <!-- Told by shape too, not only by colour. -->
              <span class="flag" role="img" aria-label={healthText(app.health[d.name])}><Icon name={healthIcon(app.health[d.name])} size={13} color={statusColor(statusOf(d.name))} /></span>
            {:else}<span class="dot" style:--c={statusColor(statusOf(d.name))}></span>{/if}
          </span>
          <span class="meta ell">{d.name} · {human(d.size)}{d.is_system ? ` · ${t('system')}` : ''}</span>
          {#if u.cap > 0}
            <span class="fill"><span style:width="{(u.used / u.cap) * 100}%" style:background={fillColor(u.used / u.cap)}></span></span>
          {/if}
        </span>
      </button>
    {/each}
    {#if !app.drivesRead}<p class="weak small wait"><span class="spin"></span> {t('Reading drives…')}</p>{/if}
    {#if app.driveError}<p class="err small" role="alert">{app.driveError}</p>{/if}
  </div>

  <div class="head"><span class="label">{t('More')}</span></div>
  <button class="place" class:on={app.place === 'all'} onclick={() => app.openPlace('all')}><Icon name="SQUARES_FOUR" size={16} /> {t('All drives')}</button>
  <button class="place" class:on={app.place === 'folders'} onclick={() => app.openPlace('folders')}><Icon name="FOLDER_OPEN" size={16} /> {t('Folders')}</button>

  <div class="grow"></div>
  <div class="foot">
    {#if update.newer}<UpdateNotice version={update.newer} />{/if}
    <AdminButton compact />
    <SettingsMenu />
    <span class="who xsmall">
      {#if app.info?.elevated}<Icon name="CROWN_SIMPLE" size={12} color="var(--yellow)" /> {t('Administrator')}
      {:else if app.info?.elevated === false}<Icon name="USER_CIRCLE" size={12} /> {t('Normal user')}{/if}
      <span class="grow"></span>
      <span>v{app.info?.version ?? ''}</span>
    </span>
  </div>
</nav>

<style>
  .rail {
    width: 236px;
    flex: none;
    display: flex;
    flex-direction: column;
    background: var(--pane);
    border-right: 1px solid var(--line);
    padding: 12px 8px 8px;
    gap: 2px;
    min-height: 0;
  }
  .logo {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 2px 8px 12px;
    font-size: var(--fs-lg);
  }
  .mark {
    width: 26px;
    height: 26px;
    border-radius: var(--radius);
    display: grid;
    place-items: center;
    background: var(--accent);
  }
  .find {
    margin: 0 4px 2px;
    color: var(--weak);
    background: var(--bg);
  }
  kbd {
    font: inherit;
    font-size: var(--fs-xs);
    padding: 0 5px;
    border: 1px solid var(--line);
    border-radius: 1px;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 8px 4px;
  }
  .drives {
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 55%;
  }
  .drive,
  .place {
    background: none;
    border: 1px solid transparent;
    text-align: left;
    white-space: normal;
    width: 100%;
  }
  .drive {
    align-items: flex-start;
    gap: 9px;
    padding: 7px 8px;
  }
  .drive:hover,
  .place:hover {
    background: var(--hover);
  }
  .drive.on,
  .place.on {
    background: var(--accent-soft);
    border-color: transparent;
    box-shadow: inset 2px 0 var(--accent);
  }
  .drive.on .meta {
    color: color-mix(in srgb, var(--weak) 55%, var(--text));
  }
  .drive.on .ico {
    color: var(--accent);
  }
  .ico {
    padding-top: 2px;
    color: var(--weak);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .name {
    font-weight: 600;
    font-size: var(--fs-sm);
  }
  .meta {
    font-family: var(--mono);
    font-size: var(--fs-xs);
    color: var(--weak);
  }
  .fill {
    height: 3px;
    border-radius: 2px;
    background: var(--track);
    overflow: hidden;
    margin-top: 3px;
  }
  .fill span {
    display: block;
    height: 100%;
  }
  .place {
    justify-content: flex-start;
    gap: 9px;
    color: var(--weak);
    padding: 6px 8px;
  }
  .place.on {
    color: var(--text);
  }
  .foot {
    display: flex;
    flex-direction: column;
    gap: 4px;
    border-top: 1px solid var(--line);
    padding-top: 8px;
  }
  .who {
    display: flex;
    align-items: center;
    gap: 5px;
    color: var(--weak);
    padding: 0 8px;
  }
  .flag {
    display: grid;
    flex: none;
  }
  .wait {
    padding: 4px 8px;
  }
  .err {
    color: var(--red);
    padding: 0 8px;
  }
</style>
