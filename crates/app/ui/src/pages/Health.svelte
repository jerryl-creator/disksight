<script lang="ts">
  import { untrack } from 'svelte';
  import { healthApi, type Attribute, type MapRow, type Drive, type HistoryData, type Identity, type StorageMap } from '../lib/api';
  import { app } from '../lib/state.svelte';
  import { human, partColor, statusColor, thousands, GREEN, RED, YELLOW } from '../lib/format';
  import { t, tf } from '../lib/i18n';
  import Icon from '../components/Icon.svelte';
  import Callout from '../components/Callout.svelte';
  import AdminButton from '../components/AdminButton.svelte';
  import LineChart from '../components/LineChart.svelte';

  let { drive }: { drive: Drive } = $props();
  // Which part shows is picked in the page bar (SMART, History…).
  const sub = $derived(app.subOf('health'));
  let hist = $state<HistoryData | null>(null);
  let metric = $state(0);
  let ident = $state<Identity | string | null>(null);
  let map = $state<StorageMap | string | null>(null);
  let autoMsg = $state<[boolean, string] | null>(null);

  const h = $derived(app.health[drive.name]);
  const hh = $derived(typeof h === 'object' ? h : null);

  async function loadHistory() {
    const h = await healthApi.history(drive.name).catch(() => null);
    // Keep the value picked; at first, what an alert is about, else the first one.
    const was = hist?.series[metric]?.label;
    const at = (f: (label: string) => boolean) => h?.series.findIndex((s) => f(s.label)) ?? -1;
    const kept = at((l) => l === was);
    metric = Math.max(kept >= 0 ? kept : at((l) => h!.alerts.some((a) => a.text.startsWith(l))), 0);
    hist = h;
  }
  const shown = $derived(hist?.series[metric]);
  /** An alert is about the value shown: its number is the bad news. */
  const shownBad = $derived(!!shown && !!hist?.alerts.some((a) => a.text.startsWith(shown.label)));
  /** The chosen value as a last column, unless the table has it already. */
  const extra = $derived(shown && shown.unit !== '°C' ? shown : undefined);
  /** Advice follows a colon in the full text; on its own it starts a sentence. */
  const sentence = (s: string) => s.replace(/^./u, (c) => c.toUpperCase());
  $effect(() => {
    void drive.name;
    void h;
    untrack(loadHistory);
  });
  $effect(() => {
    if (sub === 'info' && ident == null) healthApi.identity(drive.name).then((r) => (ident = r), (e) => (ident = String(e)));
    if (sub === 'map' && map == null) healthApi.storageMap(drive.name).then((r) => (map = r), (e) => (map = String(e)));
  });

  function again() {
    ident = null;
    map = null;
    app.loadHealth(drive.name, true);
  }
  async function auto(on: boolean) {
    try {
      autoMsg = [true, await healthApi.setAutoCheck(on)];
    } catch (e) {
      autoMsg = [false, String(e)];
    }
    loadHistory();
  }
  /** Shows a SMART attribute in the inspector. */
  function inspectAttr(a: Attribute) {
    const c = a.failing ? RED : a.watch && a.raw > 0 ? YELLOW : GREEN;
    app.inspect = {
      icon: 'HEARTBEAT',
      title: a.name,
      sub: `ID ${a.id}`,
      color: c,
      frac: a.current <= 255 ? Math.min(a.current, 100) / 100 : undefined,
      notes: a.failing
        ? [[RED, t('Below its failure threshold: the drive itself says this is failing.')]]
        : a.watch && a.raw > 0
          ? [[YELLOW, t('A counter worth watching: it should stay at zero.')]]
          : [],
      facts: [
        [t('Value'), String(a.current)],
        [t('Worst'), String(a.worst)],
        [t('Threshold'), a.threshold != null ? String(a.threshold) : '—'],
        [t('Raw'), String(a.raw)],
      ],
    };
  }

  /** Shows a row of the storage map in the inspector. */
  function inspectRow(r: MapRow) {
    const c = r.kind === 'free' ? 'var(--weak)' : partColor(r.fs === 'unknown' ? '' : r.fs);
    app.inspect = {
      icon: r.kind === 'free' ? 'PLUS' : 'SQUARES_FOUR',
      title: r.title,
      sub: `${r.kind === 'free' ? t('free space') : r.fs} · ${human(r.size)}`,
      color: c,
      notes: [...r.notes.map((n) => [YELLOW, n] as [string, string]), ...(r.kind === 'partition' ? [[alignColor(r.align), r.align_text] as [string, string]] : [])],
      facts: [
        [t('Start'), human(r.start)],
        [t('Size'), human(r.size)],
        ...(r.label ? ([[t('Label'), r.label]] as [string, string][]) : []),
        ...(r.mount ? ([[t('Mounted at'), r.mount]] as [string, string][]) : []),
        ...r.facts.map((f, i) => [i === 0 ? t('Details') : '', f] as [string, string]),
        ...r.stack.map((f) => ['↳', f.trim()] as [string, string]),
      ],
    };
  }

  // Core's answers for drives that have no SMART data to give: not a
  // problem, and administrator rights would not help.
  const NO_SMART = [
    'This is a virtual disk: it has no SMART data. That is normal in a virtual machine.',
    'This USB drive does not pass SMART data through. DiskSight tried standard ATA pass-through and the JMicron, ASMedia and Realtek NVMe bridges. Most flash drives and some enclosures pass nothing: that is normal, not a fault.',
  ];
  const noSmart = (e: string) => NO_SMART.some((m) => e.includes(m) || e.includes(t(m)));

  const levelIcon = (l: string) => (l === 'good' ? 'SHIELD_CHECK' : l === 'warning' ? 'WARNING' : 'X_CIRCLE');
  const shownInTiles = (k: string) => (k === t('Temperature') && hh?.temperature_c != null) || (k === t('Power-on hours') && hh?.power_on_hours != null);
  const alignColor = (a: string) => (a === 'misaligned' ? RED : a === 'physical' ? YELLOW : 'var(--weak)');
</script>

{#if sub === 'smart'}
  {#if !h}
    <div class="empty"><span class="spin"></span>{t('Reading health…')}</div>
  {:else if typeof h === 'string'}
    {@const normal = noSmart(h)}
    <Callout color={normal ? 'var(--accent)' : YELLOW} icon={normal ? 'INFO' : 'LOCK_SIMPLE'} title={normal ? t('No SMART data from this drive') : t('SMART data not available')} body={h}>
      {#if !normal}<AdminButton />{/if}
    </Callout>
  {:else}
    {@const life = h.life_used != null ? Math.max(0, 100 - h.life_used) : null}
    <section class="verdict" style:--c={statusColor(h.status)}>
      <span class="badge"><Icon name={levelIcon(h.status)} size={30} color="var(--c)" /></span>
      <div class="grow">
        <h2>{h.status_text}</h2>
        <p>{h.notes.length ? h.notes.join(' ') : t('No problems reported.')}{life != null ? tf(' {l}% life left.', life) : ''}</p>
        {#if life != null}<div class="progress"><div style:width="{life}%"></div></div>{/if}
      </div>
      <button onclick={again}><Icon name="ARROW_CLOCKWISE" /> {t('Read again')}</button>
    </section>

    {#if hist?.alerts.length}
      {@const a = hist.alerts[0]}
      <button class="trend" style:--c={statusColor(a.level)} onclick={() => (app.subs.health = 'history')}>
        <Icon name={levelIcon(a.level)} color="var(--c)" />
        <span class="grow">{tf('{icon}  Trend: {}', '', a.text).trim()}</span>
        <span class="weak small">{hist.alerts.length > 1 ? tf('History (+{more} more)', hist.alerts.length - 1) : t('History')}</span>
        <Icon name="CARET_RIGHT" size={12} color="var(--weak)" />
      </button>
    {/if}

    <div class="tiles">
      {#if h.temperature_c != null}<div class="tile"><span class="label">{t('Temperature')}</span><span class="value">{h.temperature_c} °C</span></div>{/if}
      {#if h.power_on_hours != null}<div class="tile"><span class="label">{t('Powered on')}</span><span class="value">{thousands(h.power_on_hours)} h</span></div>{/if}
      {#if h.written != null}<div class="tile"><span class="label">{t('Written')}</span><span class="value">{human(h.written)}</span></div>{/if}
      {#if h.spare != null}<div class="tile"><span class="label">{t('Spare')}</span><span class="value">{h.spare}%</span></div>{/if}
    </div>

    {#if h.facts.filter(([k]) => !shownInTiles(k)).length}
      <div class="card facts">
        <dl>
          {#each h.facts.filter(([k]) => !shownInTiles(k)) as [k, v]}
            <dt>{k}</dt>
            <dd>{v}</dd>
          {/each}
        </dl>
      </div>
    {/if}

    {#if h.attributes.length}
      <section class="section">
        <div class="section-head"><h2>{t('Attributes')}</h2></div>
        <div class="card flush">
          <table class="data">
            <thead><tr><th class="num">ID</th><th>{t('Attribute')}</th><th class="num">{t('Value')}</th><th class="num">{t('Worst')}</th><th class="num">{t('Threshold')}</th><th class="num">{t('Raw')}</th></tr></thead>
            <tbody>
              {#each h.attributes as a}
                {@const c = a.failing ? RED : a.watch && a.raw > 0 ? YELLOW : undefined}
                <tr class="pick" class:picked={app.inspect?.title === a.name} style:color={c} onclick={() => inspectAttr(a)}>
                  <td class="num weak">{a.id}</td>
                  <td>{#if c}<span class="dot" style:--c={c}></span>&nbsp;{/if}{a.name}</td>
                  <td class="num">{a.current}</td><td class="num">{a.worst}</td><td class="num">{a.threshold ?? '—'}</td><td class="num mono">{a.raw}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      </section>
    {/if}
  {/if}
{:else if sub === 'history'}
  {#if hist}
    {#if hist.alerts.length}
      {@const a = hist.alerts[0]}
      <section class="alert" style:--c={statusColor(a.level)}>
        <Icon name={levelIcon(a.level)} size={22} color="var(--c)" />
        <div class="grow">
          <h2>{sentence(a.advice || a.fact)}</h2>
          {#if a.advice}<p>{a.fact}</p>{/if}
          {#each hist.alerts.slice(1) as b}<p class="also"><span class="dot" style:--c={statusColor(b.level)}></span>{b.text}</p>{/each}
        </div>
        {#if a.level === 'failing'}<button class="primary" onclick={() => app.open('recover', 'image')}>{t('Image disk')}</button>{/if}
      </section>
    {:else if hist.count >= 2}
      <Callout color={GREEN} icon="SHIELD_CHECK" title={t('No worrying trends: error counters are flat.')} />
    {/if}

    {#if shown}
      <section class="block">
        <div class="bhead">
          <h2>{shown.label}</h2>
          {#if shown.points.length}<span class="now" class:bad={shownBad}>{shown.points[shown.points.length - 1][2]}</span>{/if}
          <span class="grow"></span>
          <div class="picks">
            {#each hist.series as s, i}<button class="plain" aria-pressed={metric === i} class:on={metric === i} onclick={() => (metric = i)}>{s.label}</button>{/each}
          </div>
        </div>
        <LineChart series={shown} bad={shownBad} />
      </section>
    {/if}

    <section class="block">
      <div class="bhead">
        <h2>{t('Latest readings')}</h2>
        <span class="weak small">{hist.summary}</span>
        <span class="grow"></span>
        <button onclick={again}><Icon name="ARROW_CLOCKWISE" /> {t('Read again')}</button>
      </div>
      {#if hist.latest.length}
        <table class="data flat">
          <thead><tr><th>{t('When (UTC)')}</th><th>{t('Status')}</th><th class="num">{t('Temperature')}</th><th class="num">{t('Power-on hours')}</th>{#if extra}<th class="num">{extra.label}</th>{/if}</tr></thead>
          <tbody>
            {#each hist.latest as r}
              <tr><td class="mono">{r.when}</td><td><span class="dot" style:--c={statusColor(r.status)}></span>&ensp;{r.status_text}</td><td class="num">{r.temp != null ? `${r.temp} °C` : '—'}</td><td class="num">{r.hours ?? '—'}</td>{#if extra}<td class="num">{extra.points.find((p) => p[0] === r.t)?.[2] ?? '—'}</td>{/if}</tr>
            {/each}
          </tbody>
        </table>
      {/if}
      <p class="weak small">{t('A reading is saved each time health is read here, at most once an hour unless something changed. Reading SMART needs administrator rights.')}</p>
    </section>

      <section class="block">
        <div class="bhead"><h2>{t('Automatic checks')}</h2></div>
        <div class="stack">
          <div class="row nowrap">
            <Icon name="CLOCK_COUNTER_CLOCKWISE" size={22} color={hist.auto_on ? GREEN : 'var(--weak)'} />
            <span class="weak">{hist.auto_text}</span>
          </div>
          {#if app.info?.elevated}
            <div><button class={hist.auto_on ? '' : 'primary'} onclick={() => auto(!hist!.auto_on)}>{hist.auto_on ? t('Turn off') : t('Turn on daily checks')}</button></div>
          {:else}
            <p class="weak small">{t('Turning this on or off needs administrator rights.')}</p>
            <div><AdminButton /></div>
          {/if}
          {#if autoMsg}<p style:color={autoMsg[0] ? GREEN : YELLOW}>{autoMsg[1]}</p>{/if}
        </div>
      </section>
  {:else}
    <div class="empty"><span class="spin"></span></div>
  {/if}
{:else if sub === 'info'}
  {#if ident == null}
    <div class="empty"><span class="spin"></span>{t('Reading drive details…')}</div>
  {:else if typeof ident === 'string'}
    <Callout color={RED} icon="X_CIRCLE" title={ident} />
  {:else}
    {#each ident.notes as n}<Callout color={YELLOW} icon="INFO" title={n} />{/each}
    <div class="grid">
      {#each ident.sections as s}
        <section class="card">
          <h3 class="label">{s.title}</h3>
          <dl class="two">
            {#each s.facts as [k, v]}<dt>{k}</dt><dd>{v}</dd>{/each}
          </dl>
        </section>
      {/each}
    </div>
  {/if}
{:else if map == null}
  <div class="empty"><span class="spin"></span>{t('Reading the partition table…')}</div>
{:else if typeof map === 'string'}
  <Callout color={RED} icon="X_CIRCLE" title={map} />
{:else}
  {@const m = map}
  <section class="card mapcard">
    <div class="row">
      <span class="pill" style:--c="var(--accent)">{tf('{} table', m.style)}</span>
      {#if m.disk_id}<span class="weak small mono">{tf('disk ID {id}', m.disk_id)}</span>{/if}
      {#if m.unallocated >= 16 << 20}<span class="pill">{tf('{} unallocated', human(m.unallocated))}</span>{/if}
      <span class="grow"></span>
      <button class="small" onclick={again}><Icon name="ARROW_CLOCKWISE" /> {t('Read again')}</button>
    </div>
    <div class="mapbar">
      {#each m.rows as r}
        <div
          class="seg"
          class:free={r.kind === 'free'}
          style:flex-grow={Math.max(r.size, m.size * 0.012)}
          style:--c={partColor(r.fs === 'unknown' ? '' : r.fs)}
          title={`${r.title}\n${r.fs} · ${human(r.size)}`}
        >
          <span>{r.kind === 'free' ? '' : r.mount && r.mount !== '[swap]' ? r.mount : r.fs}</span>
        </div>
      {/each}
    </div>
  </section>
  {#each m.warnings as w}<Callout color={YELLOW} icon="WARNING" title={w.split(': ')[0]} body={w.split(': ').slice(1).join(': ')} />{/each}
  {#if !m.detailed}
    <Callout icon="LOCK_SIMPLE" title={t('Showing only what the system lists')} body={tf('Filesystem details need admin ({}).', app.info?.elevate_hint ?? '')}><AdminButton /></Callout>
  {/if}
  <div class="rows">
    {#each m.rows as r}
      {@const c = r.kind === 'free' ? 'var(--track)' : partColor(r.fs === 'unknown' ? '' : r.fs)}
      <button class="prow" class:picked={app.inspect?.title === r.title} style:--c={c} onclick={() => inspectRow(r)}>
        <div class="row">
          <strong>{r.title}</strong>
          <span class="weak">{human(r.size)}</span>
          {#if r.kind !== 'free'}<span class="pill" style:--c={c}>{r.fs}</span>{/if}
          {#if r.label}<span>"{r.label}"</span>{/if}
          <span class="grow"></span>
          {#if r.kind === 'partition'}<span class="pill" style:--c={alignColor(r.align)}>{r.align_text}</span>{/if}
          {#if r.mount}<span class="pill" style:--c="var(--accent)"><Icon name="FOLDER_OPEN" size={12} /> {r.mount}</span>{/if}
        </div>
        {#if r.facts.length}<p class="weak small">{r.facts.join(' · ')}</p>{/if}
        {#each r.stack as s}<p class="small">↳ {s.trim()}</p>{/each}
        {#each r.notes as n}<p class="small" style:color={YELLOW}><Icon name="WARNING" size={12} /> {n}</p>{/each}
      </button>
    {/each}
  </div>
  {#if m.suspicious}<p class="weak small">{t('Something looks missing or damaged: a scan only reads the disk.')}</p>{/if}
{/if}

<style>
  .empty {
    flex-direction: row;
    justify-content: center;
    gap: 10px;
  }
  .verdict {
    display: flex;
    gap: 18px;
    align-items: center;
    padding: 20px 22px;
    border-radius: var(--radius-lg);
    border: 1px solid color-mix(in srgb, var(--c) 35%, transparent);
    background: color-mix(in srgb, var(--c) 8%, var(--card));
    margin-bottom: 12px;
  }
  .badge {
    width: 56px;
    height: 56px;
    border-radius: var(--radius);
    display: grid;
    place-items: center;
    background: color-mix(in srgb, var(--c) 16%, transparent);
    flex: none;
  }
  .verdict h2 {
    font-size: var(--fs-xl);
    font-weight: 650;
    color: var(--c);
  }
  .verdict .progress {
    margin-top: 10px;
    max-width: 420px;
    height: 6px;
  }
  .trend {
    width: 100%;
    justify-content: flex-start;
    background: color-mix(in srgb, var(--c) 7%, var(--card));
    border-color: color-mix(in srgb, var(--c) 35%, transparent);
    margin-bottom: 12px;
    padding: 10px 14px;
    white-space: normal;
    text-align: left;
  }
  .tiles {
    margin-bottom: 12px;
  }
  .facts {
    margin-bottom: 18px;
  }
  dl {
    display: grid;
    grid-template-columns: max-content 1fr max-content 1fr;
    gap: 8px 24px;
    margin: 0;
  }
  dl.two {
    grid-template-columns: max-content 1fr;
    margin-top: 10px;
  }
  dt {
    color: var(--weak);
  }
  dd {
    margin: 0;
    font-weight: 500;
    word-break: break-word;
  }
  .alert {
    display: flex;
    gap: 13px;
    align-items: center;
    padding: 12px 16px;
    margin-bottom: 16px;
    background: color-mix(in srgb, var(--c) 10%, var(--bg));
    border: 1px solid color-mix(in srgb, var(--c) 30%, var(--bg));
    border-left: 3px solid var(--c);
    border-radius: var(--radius);
  }
  .alert > :global(.ph) {
    align-self: flex-start;
  }
  .alert h2 {
    font-size: 14.5px;
    font-weight: 650;
  }
  .alert .also {
    color: var(--weak);
    font-size: var(--fs-sm);
    margin-top: 3px;
  }
  .also .dot {
    width: 6px;
    height: 6px;
    margin-right: 7px;
    vertical-align: 1px;
  }
  /* A flat block: a rule above it instead of a box around it. */
  .block {
    border-top: 1px solid var(--border);
    padding-top: 12px;
    margin-bottom: 18px;
  }
  .bhead {
    display: flex;
    align-items: baseline;
    gap: 4px 10px;
    flex-wrap: wrap;
    margin-bottom: 8px;
  }
  .bhead h2 {
    font-size: 14.5px;
    font-weight: 650;
  }
  .now {
    font: 600 20px/1 var(--mono);
  }
  .now.bad {
    color: var(--red);
  }
  .picks {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 14px;
  }
  .picks button {
    font-size: var(--fs-sm);
    padding: 2px 0;
    border: none;
    border-bottom: 2px solid transparent;
    border-radius: 0;
  }
  .picks button:hover {
    background: none;
  }
  .picks button.on {
    color: var(--text);
    font-weight: 600;
    border-bottom-color: var(--accent);
  }
  .flat th {
    background: none;
    border-bottom-color: var(--border);
  }
  .flat th:first-child,
  .flat td:first-child {
    padding-left: 0;
  }
  .flat th:last-child,
  .flat td:last-child {
    padding-right: 0;
  }
  .flat + p {
    margin-top: 8px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(400px, 1fr));
    gap: 14px;
  }
  .mapcard {
    margin-bottom: 12px;
  }
  .mapbar {
    display: flex;
    gap: 3px;
    height: 34px;
    margin-top: 14px;
  }
  .seg {
    flex-basis: 0;
    min-width: 6px;
    border-radius: var(--radius);
    background: var(--c);
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    color: #0b0b0b;
    font-size: var(--fs-xs);
    font-weight: 500;
  }
  .seg span {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    padding: 0 6px;
  }
  .seg.free {
    background: none;
    border: 1px dashed var(--border);
  }
  .rows {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 4px 0 12px;
  }
  .prow {
    display: block;
    width: 100%;
    text-align: left;
    white-space: normal;
    background: var(--card);
    border: 1px solid var(--line);
    border-left: 4px solid var(--c);
    border-radius: var(--radius);
    padding: 10px 14px;
  }
  .prow p {
    margin-top: 4px;
  }
  .prow:hover {
    background: var(--card);
    border-color: color-mix(in srgb, var(--accent) 40%, transparent);
    border-left-color: var(--c);
  }
  .prow.picked {
    background: color-mix(in srgb, var(--accent) 9%, var(--card));
  }
</style>
