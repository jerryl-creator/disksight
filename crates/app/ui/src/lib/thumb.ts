// Small still pictures for the grid of found files.
let worker: Worker | undefined;
let last = 0;
const waiting = new Map<number, (small: Blob | null) => void>();

/** `picture` shrunk to tile size and not animated, or null if it can't be
 *  decoded. */
export function shrink(picture: Blob): Promise<Blob | null> {
  if (!worker) {
    worker = new Worker(new URL('./thumb.worker.ts', import.meta.url), { type: 'module' });
    worker.onmessage = (e: MessageEvent<{ id: number; small: Blob | null }>) => {
      waiting.get(e.data.id)?.(e.data.small);
      waiting.delete(e.data.id);
    };
  }
  const id = ++last;
  worker.postMessage({ id, picture });
  return new Promise((done) => waiting.set(id, done));
}
