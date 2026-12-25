import { expect, test } from 'vitest';
import { LONGEST, passwordProblem } from './password';

test('only passwords that every PDF reader understands are accepted', () => {
  expect(passwordProblem('Kunci (rahasia) \\ 2026!', 'Kunci (rahasia) \\ 2026!')).toBe('');
  expect(passwordProblem('sandi é', '')).toContain('accents');
  expect(passwordProblem('a\tb', '')).toContain('common symbols');
  expect(passwordProblem('x'.repeat(LONGEST), '')).toBe('');
  expect(passwordProblem('x'.repeat(LONGEST + 1), '')).toContain('127');
});

test('a typing mistake shows once the password is repeated', () => {
  expect(passwordProblem('kunci', '')).toBe('');
  expect(passwordProblem('kunci', 'kunc')).toContain('not the same');
});
