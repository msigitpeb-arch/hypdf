import type { Report } from './engine';

/** What still helps when a size limit was missed. */
export function adviceFor({ files, blurry }: Pick<Report, 'files' | 'blurry'>): string[] {
  const advice = [];
  if (!files.some(({ name }) => /\.zip$/i.test(name))) {
    advice.push('Put the result in a zip file, if you may send one. It packs text and drawings tighter.');
  }
  if (blurry) {
    advice.push('Use the Hyper preset, if blurry scans and photos are fine. It goes further than a target size.');
  } else {
    // Scans that were compressed before cannot be reduced again.
    advice.push(
      'If these files were compressed before, start from the originals: merge them first, then compress once.',
    );
  }
  advice.push(
    'Split the PDF and send the parts separately.',
    'Delete pages you do not need, first those with photos, scans or detailed drawings.',
  );
  return advice;
}
