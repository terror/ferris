import { AnsiParser, type Segment } from '@/lib/ansi';
import { expect, test } from 'bun:test';

function parse(...chunks: string[]): Segment[] {
  const parser = new AnsiParser();

  return chunks.flatMap((chunk) => parser.parse(chunk));
}

test('styles', () => {
  const cases: [string, Segment['style']][] = [
    ['1;4', { bold: true, underline: true }],
    ['2;3', { dim: true, italic: true }],
    [
      '31;42',
      { background: 'var(--ansi-green)', foreground: 'var(--ansi-red)' },
    ],
    ['90', { foreground: 'var(--muted-foreground)' }],
    ['38;5;9', { foreground: 'var(--ansi-red)' }],
    ['38;5;208', { foreground: 'rgb(255 135 0)' }],
    ['38;5;232', { foreground: 'rgb(8 8 8)' }],
    ['48;2;1;2;3', { background: 'rgb(1 2 3)' }],
    ['38;5;999', {}],
    ['1;0', {}],
  ];

  for (const [codes, style] of cases) {
    expect(parse(`\u001B[${codes}mfoo`)).toEqual([{ style, text: 'foo' }]);
  }
});

test('sequences can be split between chunks', () => {
  expect(parse('foo\u001B', '[3', '1mbar\u001B[0m')).toEqual([
    { style: {}, text: 'foo' },
    { style: { foreground: 'var(--ansi-red)' }, text: 'bar' },
  ]);
});

test('other sequences are removed', () => {
  expect(
    parse('\u001B[2Jfoo', '\u001B]8;;bar\u001B\\baz\u001B]8;;\u0007')
  ).toEqual([
    { style: {}, text: 'foo' },
    { style: {}, text: 'baz' },
  ]);
});
