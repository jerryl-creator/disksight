// Shrinks one picture at a time, away from the page: decoding a camera
// photo takes long enough to hold up scrolling.
const WIDTH = 320;
const HEIGHT = 260;

onmessage = async (e: MessageEvent<{ id: number; picture: Blob }>) => {
  const { id, picture } = e.data;
  try {
    // Of an animation this is the first frame.
    const full = await createImageBitmap(picture);
    const k = Math.min(1, Math.max(WIDTH / full.width, HEIGHT / full.height));
    const canvas = new OffscreenCanvas(Math.max(1, Math.round(full.width * k)), Math.max(1, Math.round(full.height * k)));
    const c = canvas.getContext('2d')!;
    c.imageSmoothingQuality = 'medium';
    c.drawImage(full, 0, 0, canvas.width, canvas.height);
    full.close();
    postMessage({ id, small: await canvas.convertToBlob() });
  } catch {
    postMessage({ id, small: null });
  }
};
