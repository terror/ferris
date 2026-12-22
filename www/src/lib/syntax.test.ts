import { highlight } from '@/lib/syntax';
import { expect, test } from 'bun:test';

test('code is split into colored lines', () => {
  expect(highlight('fn foo() {}\n// bar')).toEqual([
    [
      { color: 'var(--syntax-keyword)', text: 'fn' },
      { color: '', text: ' ' },
      { color: 'var(--syntax-function)', text: 'foo' },
      { color: '', text: '() {}' },
    ],
    [{ color: 'var(--syntax-comment)', text: '// bar' }],
  ]);
});
