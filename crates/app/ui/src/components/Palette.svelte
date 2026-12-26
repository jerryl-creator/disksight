<script lang="ts">
  // Ctrl+K: type to jump to a drive, a page or a place.
  import { Command, Dialog } from 'bits-ui';
  import { app, PAGES, SUBS, title } from '../lib/state.svelte';
  import { human } from '../lib/format';
  import { t, tf } from '../lib/i18n';
  import Icon from './Icon.svelte';

  interface Entry {
    icon: string;
    label: string;
    /** Shown weaker after the label. */
    note?: string;
    /** Also found by these: the English name, a device name. */
    words: string[];
    run: () => void;
  }

  const drives = $derived<Entry[]>(
    app.drives.map((d, i) => ({
      icon: d.removable ? 'USB' : 'HARD_DRIVE',
      label: title(d),
      note: `${d.name} · ${human(d.size)}`,
      words: [d.name, d.kind, 'drive'],
      run: () => app.pickDrive(i),
    })),
  );
  const pages = $derived<Entry[]>(
    app.drive
      ? PAGES.flatMap(([tab, icon, label]) => [
          { icon, label: t(label), words: [label], run: () => app.open(tab) },
          ...(SUBS[tab] ?? []).map(([sub, icon, name]) => ({ icon, label: t(name), note: t(label), words: [name, label], run: () => app.open(tab, sub) })),
        ])
      : [],
  );
  const more = $derived<Entry[]>([
    { icon: 'SQUARES_FOUR', label: t('All drives'), words: ['All drives'], run: () => app.openPlace('all') },
    { icon: 'FOLDER_OPEN', label: t('Folders'), words: ['Folders'], run: () => app.openPlace('folders') },
    { icon: 'ARROW_CLOCKWISE', label: t('Refresh'), note: t('Drives'), words: ['Refresh drives'], run: () => app.refresh() },
    { icon: 'GEAR_SIX', label: t('Settings'), words: ['Settings theme language'], run: () => (app.settingsOpen = true) },
  ]);
  const groups = $derived<[string, Entry[]][]>([
    [t('Drives'), drives],
    [app.drive ? tf('Pages of {}', title(app.drive)) : '', pages],
    [t('More'), more],
  ]);

  /** Every typed word must be part of the label, note or other names; the
   *  library's own match also takes letters far apart. */
  function match(_: string, typed: string, words: string[] = []): number {
    const q = typed.trim().toLowerCase();
    const label = (words[0] ?? '').toLowerCase();
    const all = words.join(' ').toLowerCase();
    if (!q.split(/\s+/).every((w) => all.includes(w))) return 0;
    return label.startsWith(q) ? 1 : label.includes(q) ? 0.8 : 0.5;
  }

  function pick(e: Entry) {
    app.paletteOpen = false;
    // After this has closed and given the focus back.
    setTimeout(e.run);
  }
</script>

<Dialog.Root bind:open={app.paletteOpen}>
  <Dialog.Portal>
    <Dialog.Overlay>
      {#snippet child({ props })}{#if app.paletteOpen}<div {...props} class="back"></div>{/if}{/snippet}
    </Dialog.Overlay>
    <Dialog.Content aria-label={t('Search')}>
      {#snippet child({ props, open })}
        {#if open}
          <div {...props} class="palette">
            <Command.Root loop vimBindings={false} filter={match} label={t('Search')}>
              <div class="field">
                <Icon name="MAGNIFYING_GLASS" size={16} color="var(--weak)" />
                <Command.Input type="text" placeholder={t('Go to a drive or page…')} spellcheck={false} />
              </div>
              <Command.List>
                {#snippet child({ props })}
                  <div {...props} class="list">
                    <Command.Empty>
                      {#snippet child({ props })}<p {...props} class="none">{t('Nothing found.')}</p>{/snippet}
                    </Command.Empty>
                    {#each groups as [name, entries], g}
                      {#if entries.length}
                        <Command.Group value="g{g}">
                          <Command.GroupHeading>
                            {#snippet child({ props })}<div {...props} class="head label">{name}</div>{/snippet}
                          </Command.GroupHeading>
                          <Command.GroupItems>
                            {#each entries as e, i}
                              <Command.Item value="{g}-{i}" keywords={[e.label, e.note ?? '', ...e.words]} onSelect={() => pick(e)}>
                                {#snippet child({ props })}
                                  <div {...props} class="item">
                                    <Icon name={e.icon} size={16} />
                                    <span class="ell">{e.label}</span>
                                    {#if e.note}<span class="weak small ell">{e.note}</span>{/if}
                                  </div>
                                {/snippet}
                              </Command.Item>
                            {/each}
                          </Command.GroupItems>
                        </Command.Group>
                      {/if}
                    {/each}
                  </div>
                {/snippet}
              </Command.List>
            </Command.Root>
          </div>
        {/if}
      {/snippet}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>

<style>
  .back {
    position: fixed;
    inset: 0;
    z-index: 60;
    background: rgb(0 0 0 / 0.45);
  }
  .palette {
    position: fixed;
    top: 14vh;
    left: 0;
    right: 0;
    z-index: 61;
    margin: 0 auto;
    width: 560px;
    max-width: calc(100vw - 40px);
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-pop);
    outline: none;
    overflow: hidden;
    animation: drop 0.12s var(--ease);
  }
  @keyframes drop {
    from {
      opacity: 0;
      transform: translateY(-6px);
    }
  }
  .field {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 4px 14px;
    border-bottom: 1px solid var(--line);
  }
  .field :global(input) {
    flex: 1;
    border: none;
    background: none;
    outline: none;
    padding: 8px 0;
    font-size: var(--fs-lg);
  }
  .list {
    max-height: min(420px, 56vh);
    overflow: auto;
    padding: 4px 6px 8px;
  }
  .head {
    padding: 10px 8px 4px;
  }
  .item {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 32px;
    padding: 4px 8px;
    border-radius: var(--radius);
    cursor: pointer;
  }
  .item > :global(.ph) {
    flex: none;
    color: var(--weak);
  }
  .item:global([data-selected]) {
    background: var(--accent-soft);
  }
  .item:global([data-selected]) > :global(.ph) {
    color: var(--accent);
  }
  .none {
    padding: 22px;
    text-align: center;
    color: var(--weak);
  }
</style>
