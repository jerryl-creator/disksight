// Same output as crates/core/src/units.rs and the egui helpers.
const UNITS = ['B', 'K', 'M', 'G', 'T', 'P', 'E'];

export function human(bytes: number): string {
  let v = bytes;
  let i = 0;
  while (v >= 1024 && i < UNITS.length - 1) {
    v /= 1024;
    i++;
  }
  if (i === 0) return `${bytes}B`;
  return v < 10 ? `${v.toFixed(1)}${UNITS[i]}` : `${v.toFixed(0)}${UNITS[i]}`;
}

export function thousands(n: number): string {
  return Math.round(n).toLocaleString('en-US');
}

export const GREEN = 'var(--green)';
export const YELLOW = 'var(--yellow)';
export const RED = 'var(--red)';

/** Fill colour of a usage bar: red when nearly full. */
export function fillColor(frac: number): string {
  return frac > 0.95 ? RED : frac > 0.85 ? YELLOW : 'var(--fill, var(--accent))';
}

/** Colour of a partition by its filesystem or type. */
export function partColor(label: string | null): string {
  const l = (label ?? '').toLowerCase();
  if (!l) return 'var(--part-none)';
  if (l.includes('efi') || l.includes('fat')) return 'var(--part-fat)';
  if (l.includes('microsoft basic') || l.includes('ntfs') || l.includes('exfat')) return 'var(--part-ntfs)';
  if (l.includes('swap')) return 'var(--part-swap)';
  if (l.includes('lvm') || l.includes('crypt') || l.includes('luks')) return 'var(--part-lvm)';
  if (l.includes('raid')) return 'var(--part-raid)';
  if (l.includes('reserved') || l.includes('recovery') || l.includes('bios boot')) return 'var(--part-none)';
  if (['linux', 'ext', 'btrfs', 'xfs', 'f2fs'].some((k) => l.includes(k))) return 'var(--part-linux)';
  return 'var(--part-other)';
}

export function statusColor(s: string | undefined): string {
  return s === 'good' ? GREEN : s === 'warning' ? YELLOW : s === 'failing' ? RED : 'var(--weak)';
}
