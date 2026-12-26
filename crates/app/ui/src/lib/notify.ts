// Short messages in the corner (toasts): how a job ended while another page
// was open, and small things that worked or failed.
import { toast } from 'svelte-sonner';
import { filesApi, cloneApi, recApi, remapApi, spaceApi, testsApi, type Job } from './api';
import { human, thousands } from './format';
import { t, tf } from './i18n';

interface Ending {
  level: 'success' | 'warning' | 'error';
  title: string;
  body: string;
}

const good = (title: string, body: string): Ending => ({ level: 'success', title, body });
const warn = (title: string, body: string): Ending => ({ level: 'warning', title, body });
const bad = (title: string, body: string): Ending => ({ level: 'error', title, body });

/** The status once `done` says it ended: a job can leave the list just
 *  before its result is there. Null when it doesn't (a new one started). */
async function ended<T>(get: () => Promise<T | null>, done: (s: T) => boolean): Promise<T | null> {
  for (let i = 0; i < 6; i++) {
    const s = await get();
    if (s && done(s)) return s;
    await new Promise((r) => setTimeout(r, 250));
  }
  return null;
}

/** How `job` ended, from its page's own status, so the message says what
 *  the page says. Null: nothing to tell (stopped by hand, or a small job). */
async function ending(job: Job): Promise<Ending | null> {
  switch (job.page) {
    case 'tests/surface': {
      if (job.icon === 'SHIELD_CHECK') {
        const s = await ended(remapApi.status, (s) => s.finished);
        const title = t('Repair bad sectors');
        if (s?.result === 'failed') return bad(title, s.error ?? t('The repair failed'));
        if (s?.result === 'fixed') return good(title, t('Every listed sector reads again'));
        if (s?.result === 'still_bad') return bad(title, t('Some sectors could not be fixed'));
        return null;
      }
      const s = await ended(() => testsApi.surfaceStatus(1), (s) => s.finished);
      const title = s ? `${t('Surface scan')} · ${s.disk}` : '';
      if (s?.error) return bad(title, s.error);
      if (s?.state === 'clean') return good(title, s.state_text);
      if (s?.state === 'errors') return bad(title, s.state_text);
      return null;
    }
    case 'tests/speed': {
      const s = await ended(testsApi.benchStatus, (s) => s.finished);
      if (s?.error) return bad(t('Speed test'), s.error);
      return s && s.fraction >= 1 ? good(t('Speed test'), t('Finished')) : null;
    }
    case 'tests/verify': {
      const s = await ended(() => testsApi.verifyStatus(1), (s) => s.finished);
      if (!s) return null;
      const end = s.level === 'good' ? good : s.level === 'failing' ? bad : warn;
      return s.error ? bad(t('Fill & verify'), s.error) : end(t('Fill & verify'), s.verdict ?? '');
    }
    case 'recover/image': {
      const s = await ended(() => recApi.imgStatus(1), (s) => s.finished);
      if (s?.error) return bad(t('Imaging failed'), s.error);
      if (s?.state === 'done') return good(t('Image disk'), s.state_text);
      if (s?.state === 'bad') return warn(t('Image disk'), s.state_text);
      return null;
    }
    case 'recover/lost': {
      const s = await ended(recApi.lostStatus, (s) => s.finished);
      if (s?.error) return bad(t('Lost partitions'), s.error);
      return s && s.fraction >= 1 ? good(t('Lost partitions'), s.summary) : null;
    }
    case 'recover/clone': {
      const s = await ended(cloneApi.status, (s) => s.finished);
      const title = `${t('Clone')}: ${s?.title}`;
      if (s?.result === 'done') return good(title, s.body);
      if (s?.result === 'bad') return warn(title, s.body.split('\n')[0]);
      if (s?.result === 'failed') return bad(title, s.body.split('\n')[0]);
      return null;
    }
    case 'recover/report': {
      const s = await ended(recApi.reportStatus, (s) => !s.running);
      if (s?.error) return bad(t('Report'), s.error);
      return s?.path ? good(t('Report saved'), s.path) : null;
    }
    case 'recover/files': {
      // The check of a found list runs by itself; its result is in the list.
      if (job.icon === 'SHIELD_CHECK') return null;
      if (job.icon === 'LIFEBUOY') {
        const s = await ended(filesApi.status, (s) => !s.copying && !!s.result);
        return s?.result ? (s.result.ok ? good : bad)(s.result.title, s.result.body) : null;
      }
      const s = await ended(filesApi.status, (s) => !s.reading);
      if (s?.error) return bad(t('Recover files'), s.error);
      return s?.has_listing ? good(t('Recover files'), tf('{} files', thousands(s.total))) : null;
    }
    case 'space': {
      const s = await ended(spaceApi.status, (s) => !s.running);
      if (s?.error) return bad(t('The scan failed'), s.error);
      return s?.has_tree ? good(`${t('Space')} · ${s.root}`, tf('{} files · {}', thousands(s.files), human(s.bytes))) : null;
    }
  }
  return null;
}

const idOf = (page: string) => `job:${page}`;

/** Tells how `job` ended, with a button to its page. Bad news stays until
 *  it is closed or the page is opened. `seen` is asked again at the end:
 *  the page may have been opened meanwhile. */
export async function jobEnded(job: Job, seen: () => boolean, show: () => void) {
  if (seen()) return;
  const e = await ending(job).catch(() => null);
  if (!e || seen()) return;
  toast[e.level](e.title, {
    id: idOf(job.page),
    description: e.body,
    duration: e.level === 'success' ? 8000 : Infinity,
    action: { label: t('Show'), onClick: show },
  });
}

/** The page is open: its message has nothing more to say. */
export function pageOpened(page: string) {
  toast.dismiss(idOf(page));
}

export function worked(title: string, body = '') {
  toast.success(title, { description: body });
}

/** For `.catch(...)` of small actions that have no place of their own. */
export function failed(title: string) {
  return (e: unknown) => {
    toast.error(title, { description: String(e), duration: 12000 });
  };
}
