/** Makes a clickable table row work from the keyboard: Tab reaches it, and
 *  Enter or Space picks it like a click. */
export function pickable(row: HTMLTableRowElement) {
  row.tabIndex = 0;
  const key = (e: KeyboardEvent) => {
    if (e.target !== row || (e.key !== 'Enter' && e.key !== ' ')) return;
    e.preventDefault();
    row.click();
  };
  row.addEventListener('keydown', key);
  return () => row.removeEventListener('keydown', key);
}
