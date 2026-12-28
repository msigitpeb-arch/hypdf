import { describe, expect, it } from 'vitest';
import { CATEGORIES, TOOLS, searchTools } from './tools';

describe('tools catalog', () => {
  it('has 19 tools with unique ids in the expected category order', () => {
    const all = CATEGORIES.flatMap(({ tools }) => tools);
    expect(all).toHaveLength(19);
    expect(TOOLS.size).toBe(19);
    expect(new Set(all.map(({ id }) => id)).size).toBe(19);
    expect(CATEGORIES.map(({ name }) => name)).toEqual([
      'Automate',
      'Edit',
      'Organize Pages',
      'Convert to PDF',
      'Convert from PDF',
      'Optimize and Adjust',
      'Password',
    ]);
  });

  it('searches by name and summary ignoring case', () => {
    const found = searchTools('MERGE').flatMap(({ tools }) => tools.map(({ id }) => id));
    expect(found).toContain('merge');
    expect(found).toContain('multi');
    expect(searchTools('fax')).toEqual([]);
  });
});
