import { parseLink } from '@/lib/target';
import { expect, test } from 'bun:test';

test('links can be imported', () => {
  const id = '0123456789abcdef0123456789abcdef';

  const cases: [string, string | undefined][] = [
    [`https://gist.github.com/${id}`, `/?gist=${id}`],
    [`https://gist.github.com/foo/${id}#file-bar-rs\n`, `/?gist=${id}`],
    [
      `https://play.rust-lang.org/?version=stable&edition=2024&gist=${id}`,
      `/?gist=${id}`,
    ],
    ['https://play.rust-lang.org/?code=foo+%2B%0A', '/?code=foo+%2B%0A'],
    ['https://play.rust-lang.org/', undefined],
    ['https://gist.github.com/foo', undefined],
    [`https://example.com/?gist=${id}`, undefined],
    [`// https://gist.github.com/${id}`, undefined],
    ['foo', undefined],
  ];

  for (const [link, expected] of cases) {
    expect(parseLink(link)).toBe(expected);
  }
});
