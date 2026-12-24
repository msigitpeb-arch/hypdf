import { expect, it } from 'vitest';
import { adviceFor } from './advice';
import { compressionOf } from './compression';

it('turns a choice into what the engine understands', () => {
  expect(compressionOf({ mode: 'hyper', amount: null, unit: 'MB' })).toBe('hyper');
  expect(compressionOf({ mode: 'target', amount: 1.5, unit: 'KB' })).toEqual({ limit: 1536 });
});

it.each([null, 0, -1])('refuses a target size of %s', (amount) => {
  expect(compressionOf({ mode: 'target', amount, unit: 'MB' })).toBeNull();
});

it('only suggests what was not done yet', () => {
  const pdf = adviceFor({ files: [{ name: 'a.pdf', size: 1 }], blurry: true }).join();
  expect(pdf).toContain('zip');
  expect(pdf).toContain('Hyper');
  expect(pdf).not.toContain('originals');
  const zip = adviceFor({ files: [{ name: 'a.zip', size: 1 }], blurry: false }).join();
  expect(zip).not.toContain('zip');
  expect(zip).not.toContain('Hyper');
  expect(zip).toContain('merge them first');
});
