import { addPicture, type Point } from './engine';
import type { Signature } from './sign';

/** Pixels per CSS pixel of the drawing pad, so that a signature prints sharply. */
const DETAIL = 4;
const FONT_SIZE = 200;
const LONGEST_SIDE = 1600;
/** Paper in a photo is never fully white. Between the two, ink fades out. */
const PAPER = 215;
const INK = 150;

function canvas(width: number, height: number) {
  const context = new OffscreenCanvas(Math.ceil(width), Math.ceil(height)).getContext('2d', {
    willReadFrequently: true,
  });
  if (!context) throw new Error('This computer cannot draw the signature.');
  return context;
}
type Context = ReturnType<typeof canvas>;

/** A smooth line through the points of one stroke. */
export function strokePath(points: readonly Point[]): string {
  const [first, ...rest] = points;
  if (!first) return '';
  if (rest.length === 0) return `M${first} L${first}`;
  const curves = rest.slice(0, -1).map((point, i) => {
    const next = rest[i + 1]!;
    return `Q${point} ${(point[0] + next[0]) / 2},${(point[1] + next[1]) / 2}`;
  });
  return `M${first} ${curves.join(' ')} L${rest.at(-1)}`;
}

export function drawn(strokes: Point[][], [width, height]: Point, colour: string, line: number) {
  const context = canvas(width * DETAIL, height * DETAIL);
  context.scale(DETAIL, DETAIL);
  context.strokeStyle = colour;
  context.lineWidth = line;
  context.lineCap = context.lineJoin = 'round';
  strokes.forEach((points) => context.stroke(new Path2D(strokePath(points))));
  return finish(context);
}

export async function typed(text: string, font: string, colour: string) {
  const style = `${FONT_SIZE}px ${font}`;
  // A canvas does not wait for fonts and would draw with another one.
  await document.fonts.load(style, text);
  const ruler = canvas(1, 1);
  ruler.font = style;
  const width = ruler.measureText(text).width + FONT_SIZE;
  const context = canvas(Math.min(width, 8000), FONT_SIZE * 2);
  context.font = style;
  context.fillStyle = colour;
  context.fillText(text, FONT_SIZE / 2, FONT_SIZE * 1.3);
  return finish(context);
}

export async function uploaded(file: File, clearPaper: boolean) {
  const image = await createImageBitmap(file);
  const scale = Math.min(1, LONGEST_SIDE / Math.max(image.width, image.height));
  const context = canvas(image.width * scale, image.height * scale);
  context.drawImage(image, 0, 0, context.canvas.width, context.canvas.height);
  if (clearPaper) {
    const pixels = context.getImageData(0, 0, context.canvas.width, context.canvas.height);
    removePaper(pixels.data);
    context.putImageData(pixels, 0, 0);
  }
  return finish(context);
}

/** Makes light pixels see-through. */
export function removePaper(data: Uint8ClampedArray) {
  for (let i = 0; i < data.length; i += 4) {
    const darkest = Math.min(data[i]!, data[i + 1]!, data[i + 2]!);
    const kept = Math.min(1, Math.max(0, (PAPER - darkest) / (PAPER - INK)));
    data[i + 3] = data[i + 3]! * kept;
  }
}

/** The rows and columns that are not empty, or null if nothing is visible. */
export function visibleArea(data: Uint8ClampedArray, width: number) {
  let [left, top, right, bottom] = [width, Infinity, -1, -1];
  for (let i = 3; i < data.length; i += 4) {
    if (data[i] === 0) continue;
    const x = ((i - 3) / 4) % width;
    const y = Math.floor((i - 3) / 4 / width);
    left = Math.min(left, x);
    right = Math.max(right, x);
    top = Math.min(top, y);
    bottom = y;
  }
  return right < 0 ? null : { left, top, width: right - left + 1, height: bottom - top + 1 };
}

/** Trims the empty border and hands the picture to the engine. */
async function finish(context: Context): Promise<Signature> {
  const whole = context.canvas;
  const area = visibleArea(context.getImageData(0, 0, whole.width, whole.height).data, whole.width);
  if (!area) throw new Error('The signature is empty.');
  const trimmed = canvas(area.width, area.height);
  trimmed.drawImage(whole, -area.left, -area.top);
  const png = await trimmed.canvas.convertToBlob({ type: 'image/png' });
  const picture = await addPicture(new Uint8Array(await png.arrayBuffer()));
  return { picture, url: URL.createObjectURL(png), ratio: area.width / area.height };
}
