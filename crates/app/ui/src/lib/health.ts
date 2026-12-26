// What to say about a drive's health in one line, also when it can't be read.
import type { Health } from './api';
import { t } from './i18n';
import { app } from './state.svelte';

// Core's answers for drives that have no SMART data to give: not a
// problem, and administrator rights would not help.
const NO_SMART = [
  'This is a virtual disk: it has no SMART data. That is normal in a virtual machine.',
  'This USB drive does not pass SMART data through. DiskSight tried standard ATA pass-through and the JMicron, ASMedia and Realtek NVMe bridges. Most flash drives and some enclosures pass nothing: that is normal, not a fault.',
];

/** The error says the drive has no SMART data, rather than that reading failed. */
export const noSmart = (e: string) => NO_SMART.some((m) => e.includes(m) || e.includes(t(m)));

export function healthText(h: Health | string | undefined): string {
  if (!h) return t('Reading health…');
  if (typeof h === 'object') return h.status_text;
  if (noSmart(h)) return t('No SMART data from this drive');
  return app.info?.elevated ? t('SMART data not available') : t('Health needs admin');
}

export function healthIcon(h: Health | string | undefined): string {
  if (typeof h === 'object') return h.status === 'good' ? 'SHIELD_CHECK' : h.status === 'warning' ? 'WARNING' : 'X_CIRCLE';
  return h && (noSmart(h) || app.info?.elevated) ? 'INFO' : 'LOCK_SIMPLE';
}
