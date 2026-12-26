// State of the Space page: the scan, the folder being looked at and the
// selection. The tree itself stays on the Rust side.
import { human } from './format';
import { t, tf } from './i18n';
import { failed, worked } from './notify';
import { spaceApi, type Folder, type ScanStatus, type Suggestion, type TrashPlan } from './api';

export type View = 'treemap' | 'list' | 'files';

/** Where the folder at `path` is after the items at `removed` are gone:
 *  the ones after a removed item move up. If it is gone itself, the folder
 *  that held it. */
export function pathAfter(path: number[], removed: number[][]): number[] {
  const out = [...path];
  for (const r of removed) {
    const k = r.length - 1;
    if (r.slice(0, k).some((x, i) => x !== path[i]) || path.length <= k) continue;
    if (r[k] === path[k]) return pathAfter(path.slice(0, k), removed);
    if (r[k] < path[k]) out[k]--;
  }
  return out;
}

class SpaceState {
  status = $state<ScanStatus | null>(null);
  folder = $state<Folder | null>(null);
  path = $state<number[]>([]);
  /** Selected child indices of the open folder. */
  selected = $state<number[]>([]);
  view = $state<View>('treemap');
  input = $state('');
  error = $state<string | null>(null);
  suggestions = $state<Suggestion[]>([]);
  /** Drive whose main volume was scanned for its Space tab. */
  scannedFor = $state<string | null>(null);
  /** An open "move to trash" confirmation. */
  confirm = $state<{ generation: number; plans: TrashPlan[]; result: string[] | null } | null>(null);
  /** Items are being moved to the trash right now. */
  trashing = $state(false);
  cleanupOpen = $state(false);
  private seen = -1;
  private follow = 0;

  async scan(path: string, forDrive: string | null = null) {
    this.error = null;
    this.input = path;
    this.scannedFor = forDrive;
    this.loads++; // An answer about the old scan no longer counts.
    this.follow++;
    try {
      await spaceApi.start(path);
      this.path = [];
      this.selected = [];
      this.folder = null;
    } catch (e) {
      this.error = String(e);
    }
    this.poll();
  }

  /** Follows the scan until it ends, then loads what changed. Only the
   *  newest call goes on: an older one, still loading the last scan's
   *  result, must not stop it. */
  async poll() {
    const n = ++this.follow;
    for (;;) {
      const s = await spaceApi.status().catch(() => null);
      if (n !== this.follow) return;
      if (s) this.status = s;
      if (s && !s.running) {
        if (s.generation === this.seen) return;
        await this.load();
        const found = s.has_tree ? await spaceApi.cleanup().catch(() => []) : [];
        if (n !== this.follow) return;
        this.suggestions = found;
        this.seen = s.generation;
        this.demo();
        return;
      }
      await new Promise((r) => setTimeout(r, 300));
      if (n !== this.follow) return;
    }
  }

  /** Debug builds (DISKSIGHT_DEMO), for screenshots: open a view or dialog. */
  demoMode: string | null = null;
  private demo() {
    const d = this.demoMode;
    if (!d || !this.folder) return;
    this.demoMode = null;
    if (d === 'list' || d === 'files') this.view = d;
    if (d === 'cleanup') this.cleanupOpen = true;
    if (d === 'trash') this.askTrash(this.suggestions.slice(0, 2).map((s) => s.path));
    if (d === 'select') this.selected = [0];
  }

  private loads = 0;
  async load() {
    // Only the newest call counts: a slow older answer must not show another
    // folder than `path` says.
    const n = ++this.loads;
    if (!this.status?.has_tree) {
      this.folder = null;
      return;
    }
    let f: Folder;
    try {
      f = await spaceApi.folder(this.path);
    } catch {
      if (n !== this.loads) return;
      this.path = [];
      f = await spaceApi.folder([]);
    }
    if (n !== this.loads) return;
    this.folder = f;
    this.selected = this.selected.filter((i) => i < (this.folder?.children.length ?? 0));
  }

  open(i: number) {
    this.path = [...this.path, i];
    this.selected = [];
    this.load();
  }

  up(levels = 1) {
    if (!this.path.length) return;
    this.path = this.path.slice(0, Math.max(0, this.path.length - levels));
    this.selected = [];
    this.load();
  }

  select(i: number, add: boolean) {
    if (add) this.selected = this.selected.includes(i) ? this.selected.filter((x) => x !== i) : [...this.selected, i];
    else this.selected = [i];
  }

  reveal(path: number[]) {
    spaceApi.reveal(path).catch(failed(t('Could not open the file manager')));
  }

  async askTrash(items: number[][]) {
    if (!items.length) return;
    try {
      const [generation, plans] = await spaceApi.trashPlan(items);
      this.confirm = { generation, plans, result: null };
    } catch (e) {
      failed(t('Move to trash'))(e);
    }
  }

  async doTrash() {
    const c = this.confirm;
    if (!c || this.trashing) return;
    this.trashing = true;
    const ok = c.plans.filter((p) => !p.problems.length).map((p) => p.path);
    try {
      c.result = await spaceApi.trashApply(c.generation, ok);
      const gone = new Set(c.result.filter((l) => l.startsWith('✓ ')).map((l) => l.slice(2)));
      this.path = pathAfter(this.path, c.plans.filter((p) => gone.has(p.full)).map((p) => p.path));
    } catch (e) {
      c.result = [`✗ ${e}`];
    }
    this.trashing = false;
    // All fine: no second dialog to close, just a word that it's done.
    if (c.result.length && c.result.every((l) => l.startsWith('✓ '))) {
      this.confirm = null;
      const size = c.plans.filter((p) => !p.problems.length).reduce((a, p) => a + p.size, 0);
      worked(t('Moved to the trash'), tf('{} items · {}', ok.length, human(size)));
    }
    this.selected = [];
    this.seen = -1;
    this.poll();
  }
}

export const space = new SpaceState();
