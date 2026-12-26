// What the whole interface shares: drives, the picked drive and page,
// health results and running jobs.
import { update } from './update.svelte';
import { listen } from '@tauri-apps/api/event';
import { api, type Drive, type Health, type Info, type Job } from './api';
import { setTable } from './i18n';
import { space } from './space.svelte';
import { jobEnded } from './notify';

const TABS: Tab[] = ['overview', 'space', 'health', 'tests', 'partitions', 'recover'];

/** Pages of a drive, shown as tabs. */
export type Tab = 'overview' | 'space' | 'health' | 'tests' | 'partitions' | 'recover';
/** What the inspector (right pane) shows about the selected item. */
export interface Inspect {
  icon: string;
  title: string;
  /** A line under the title. */
  sub?: string;
  color?: string;
  /** Key facts, as label and value. */
  facts: [string, string][];
  /** Coloured notes: [colour, text]. */
  notes?: [string, string][];
  /** A bar under the title, 0..1. */
  frac?: number;
  actions?: { icon: string; label: string; run: () => void; danger?: boolean }[];
}

/** What the window shows: a drive's pages, all drives, or any folder. */
export type Place = 'drive' | 'all' | 'folders';

/** The pages of a drive, in the top bar: id, icon, label. */
export const PAGES: [Tab, string, string][] = [
  ['overview', 'HOUSE', 'Overview'],
  ['space', 'CHART_PIE_SLICE', 'Space'],
  ['health', 'HEARTBEAT', 'Health'],
  ['tests', 'GAUGE', 'Tests'],
  ['partitions', 'SQUARES_FOUR', 'Partitions'],
  ['recover', 'LIFEBUOY', 'Recover'],
];

/** Each page's sub-pages, shown in the bar under the top bar; the first is the default. */
export const SUBS: Partial<Record<Tab, [string, string, string][]>> = {
  health: [
    ['smart', 'HEARTBEAT', 'SMART'],
    ['history', 'CHART_LINE_UP', 'History'],
    ['info', 'IDENTIFICATION_CARD', 'Drive info'],
    ['map', 'TREE_STRUCTURE', 'Storage map'],
  ],
  tests: [
    ['surface', 'GRID_FOUR', 'Surface scan (read-only)'],
    ['speed', 'LIGHTNING', 'Speed'],
    ['verify', 'SHIELD_CHECK', 'Fill & verify'],
  ],
  recover: [
    ['assistant', 'COMPASS', 'Assistant'],
    ['image', 'COPY', 'Image disk'],
    ['lost', 'MAGNIFYING_GLASS', 'Lost partitions'],
    ['files', 'ARROW_U_UP_LEFT', 'Recover files'],
    ['clone', 'COPY', 'Clone'],
    ['report', 'CLIPBOARD_TEXT', 'Report'],
  ],
};

class AppState {
  info = $state<Info | null>(null);
  drives = $state<Drive[]>([]);
  driveError = $state<string | null>(null);
  /** The drives were read once (or that failed). */
  drivesRead = $state(false);
  sel = $state(0);
  place = $state<Place>('drive');
  tab = $state<Tab>('overview');
  /** Health per drive name; a string is the error. */
  health = $state<Record<string, Health | string>>({});
  jobs = $state<Job[]>([]);
  theme = $state('instrument');
  /** The sub-page shown on each page (SUBS); kept when switching drives. */
  subs = $state<Record<string, string>>({});
  /** Bumped by go(), so the page opens again on its sub-page. */
  navGen = $state(0);
  /** The settings pop-over. */
  settingsOpen = $state(false);
  /** The Ctrl+K search. */
  paletteOpen = $state(false);
  /** The selected item, shown in the inspector; null shows the drive. */
  inspect = $state<Inspect | null>(null);
  /** Whether the inspector pane is shown. */
  inspectorOpen = $state(true);
  /** Too narrow for three panes: the inspector then opens over the page. */
  narrow = $state(false);
  /** The inspector was opened over the page (narrow windows). */
  detailsOver = $state(false);
  /** Jobs still running when the window was asked to close. */
  closing = $state<string[] | null>(null);
  /** Bumped when the translations change, so text re-renders. */
  langGen = $state(0);

  drive = $derived(this.drives[this.sel] as Drive | undefined);

  async start() {
    this.info = await api.info();
    const theme = this.info.settings['theme'];
    if (theme) this.setTheme(theme.toLowerCase().replace(/ /g, '-'), false);
    if (this.info.lang !== 'en') setTable(await api.translations(this.info.lang));
    this.langGen++;
    await this.loadDrives();
    for (const d of this.drives) this.loadHealth(d.name);
    space.demoMode = this.info.demo;
    const start = this.info.start_tab;
    // Debug screenshots (DISKSIGHT_DEMO): open the page and sub-page shown.
    const demo = this.info.demo ?? '';
    const testDemo = ['surface', 'speed', 'verify', 'repair'].includes(demo);
    if (demo === 'settings') this.settingsOpen = true;
    if (['history', 'info', 'map'].includes(demo)) {
      this.tab = 'health';
      this.subs.health = demo;
    } else if (demo.startsWith('parts')) {
      this.tab = 'partitions';
    } else if (['assistant', 'image', 'lost', 'report', 'recfiles', 'recgrid', 'clone', 'clone-windows', 'clone-linux'].includes(demo)) {
      this.tab = 'recover';
      this.subs.recover = demo.startsWith('rec') ? 'files' : demo.startsWith('clone') ? 'clone' : demo;
    } else if (testDemo) {
      this.tab = 'tests';
      this.subs.tests = demo === 'repair' ? 'surface' : demo;
      const i = this.drives.findIndex((d) => d.name === 'test0');
      if (i >= 0) this.sel = i;
    } else if (this.info.start_path) {
      this.place = 'folders';
      space.scan(this.info.start_path);
    } else if (start && (TABS as string[]).includes(start.split('/')[0])) {
      // A page and sub-page ("recover/clone"), e.g. after restarting as administrator.
      this.go(start);
    } else if (start === 'all' || start === 'folders') {
      this.place = start;
    } else if (start === 'recovery') {
      this.tab = 'recover';
    }
    // Listen first, so a job starting right now isn't missed.
    // Not in screenshots.
    if (!this.info.demo) update.start();
    await listen('job-added', () => this.pollJobs());
    await listen<string[]>('close-asked', (e) => (this.closing = e.payload));
    this.pollJobs();
  }

  async loadDrives() {
    try {
      const was = this.drives[this.sel]?.name;
      this.drives = await api.drives();
      this.driveError = null;
      // Keep the same drive selected when the list order changes.
      const i = this.drives.findIndex((d) => d.name === was);
      this.sel = i >= 0 ? i : Math.min(this.sel, Math.max(this.drives.length - 1, 0));
    } catch (e) {
      this.driveError = String(e);
    }
    this.drivesRead = true;
  }

  async loadHealth(name: string, force = false) {
    try {
      const h = await api.health(name, force);
      this.health = { ...this.health, [name]: h };
    } catch (e) {
      this.health = { ...this.health, [name]: String(e) };
    }
  }

  private jobsKey = '';
  private jobsLook = 0;
  private jobsTimer: ReturnType<typeof setTimeout> | undefined;

  /** Follows background jobs while any run. When idle it stops: the
   *  `job-added` event starts it again. */
  async pollJobs() {
    clearTimeout(this.jobsTimer);
    const n = ++this.jobsLook;
    let again = false;
    try {
      const jobs = await api.jobs();
      if (n !== this.jobsLook) return; // A newer look is on its way.
      const key = JSON.stringify(jobs);
      if (key !== this.jobsKey) {
        this.jobsKey = key;
        const gone = this.jobs.filter((j) => !jobs.some((x) => x.id === j.id));
        this.jobs = jobs;
        for (const j of gone) jobEnded(j, () => !!this.closing || this.pageKey() === j.page, () => this.showJob(j.page));
      }
    } catch {
      again = true;
    }
    clearTimeout(this.jobsTimer);
    if (again || this.jobs.length) this.jobsTimer = setTimeout(() => this.pollJobs(), 400);
  }

  /** Reads the drives and their health again. */
  async refresh() {
    await this.loadDrives();
    for (const d of this.drives) this.loadHealth(d.name, true);
  }

  /** The page shown, as jobs name it; a folder scan's is "space" too. */
  pageKey(): string {
    return this.place === 'folders' ? 'space' : this.here();
  }

  /** Opens the page of a finished job: a folder scan where it was started,
   *  since another drive's Space page would scan that drive instead. */
  private showJob(page: string) {
    // An open dialog must be answered first.
    if (document.querySelector('[data-dialog-content]')) return;
    if (page === 'space') {
      const i = this.drives.findIndex((d) => d.name === space.scannedFor);
      if (i < 0) return this.openPlace('folders');
      this.sel = i;
    }
    this.go(page);
  }

  /** Whether the page has an inspector: Recover files has its own preview
   *  pane, and All drives has nothing to inspect. */
  hasInspector = $derived(this.place !== 'all' && !(this.place === 'drive' && this.tab === 'recover' && this.subOf('recover') === 'files'));
  /** Whether the inspector shows. In a narrow window, picking a row opens it. */
  inspecting = $derived(this.hasInspector && (this.narrow ? this.detailsOver || !!this.inspect : this.inspectorOpen));

  toggleInspector() {
    if (this.narrow) this.closeOver(!this.inspecting);
    else this.inspectorOpen = !this.inspectorOpen;
  }

  /** Closes the inspector over the page and drops the selection it shows. */
  closeOver(open = false) {
    this.detailsOver = open;
    if (!open) this.inspect = null;
  }

  pickDrive(i: number) {
    this.sel = i;
    this.place = 'drive';
    this.closeOver();
  }

  /** Opens a page of the drive (and a sub-page), clearing the selection. */
  open(tab: Tab, sub?: string) {
    this.place = 'drive';
    this.tab = tab;
    if (sub) this.subs[tab] = sub;
    this.closeOver();
  }

  /** Shows a place that isn't one drive. */
  openPlace(place: Place) {
    this.place = place;
    this.closeOver();
  }

  /** Where the window is now, to reopen there ("recover/clone", "folders"). */
  here(): string {
    if (this.place !== 'drive') return this.place;
    const sub = this.subOf(this.tab);
    return sub ? `${this.tab}/${sub}` : this.tab;
  }

  /** The sub-page shown on `tab`. */
  subOf(tab: Tab): string {
    return this.subs[tab] ?? SUBS[tab]?.[0][0] ?? '';
  }

  /** Switches the language, Rust's text included. */
  async setLanguage(code: string) {
    setTable(await api.setLanguage(code));
    if (this.info) this.info.lang = code;
    this.langGen++;
  }

  /** Opens a page, as "tab" or "tab/sub" (job tray, assistant buttons). */
  go(page: string) {
    const [tab, sub] = page.split('/');
    if (tab === 'folders') {
      this.openPlace('folders');
      return;
    }
    if (!(TABS as string[]).includes(tab)) return;
    if (sub && SUBS[tab as Tab]?.some((x) => x[0] === sub)) this.subs[tab] = sub;
    this.navGen++;
    this.place = 'drive';
    this.tab = tab as Tab;
    this.closeOver();
  }

  setTheme(name: string, save = true) {
    this.theme = name;
    document.documentElement.dataset.theme = name;
    if (save) api.setSetting('theme', name.replace(/-/g, ' ')).catch(() => {});
  }
}

export const app = new AppState();

/** Used and total bytes of a drive's mounted filesystems. */
export function usage(d: Drive): { used: number; cap: number } {
  let used = 0;
  let cap = 0;
  for (const p of d.partitions) {
    if (p.fs_total != null && p.fs_free != null) {
      used += p.fs_total - p.fs_free;
      cap += p.fs_total;
    }
  }
  return { used, cap };
}

export function title(d: Drive): string {
  return d.model.trim() || d.name;
}
