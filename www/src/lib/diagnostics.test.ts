import { edits, showDiagnostics, type Span } from '@/lib/diagnostics';
import { type Diagnostic, forEachDiagnostic } from '@codemirror/lint';
import { EditorView } from '@codemirror/view';
import { expect, test } from 'bun:test';

function span(
  start: number,
  end: number,
  replacement: string | null = null,
  file = 'main.rs'
): Span {
  return {
    column_end: end,
    column_start: start,
    expansion: null,
    file_name: file,
    is_primary: true,
    label: null,
    line_end: 1,
    line_start: 1,
    suggested_replacement: replacement,
    suggestion_applicability: 'MaybeIncorrect',
  };
}

type Child = [string, ...Span[]];

function open(doc: string, primary: Span, ...help: Child[]) {
  const view = new EditorView({ doc, extensions: [edits] });

  showDiagnostics(view, doc, [
    {
      children: help.map(([message, ...spans]) => ({
        level: 'help',
        message,
        spans,
      })),
      code: { code: 'E0425' },
      level: 'error',
      message: 'foo',
      rendered: null,
      spans: [primary],
    },
  ]);

  return view;
}

function shown(view: EditorView) {
  const diagnostics: Diagnostic[] = [];

  forEachDiagnostic(view.state, (diagnostic, from, to) => {
    diagnostics.push({ ...diagnostic, from, to });
  });

  return diagnostics;
}

test('diagnostics', () => {
  expect(shown(open('é😀 foo', span(4, 7), ['bar']))).toEqual([
    {
      actions: [],
      from: 4,
      message: 'foo\nhelp: bar',
      severity: 'error',
      source: 'E0425',
      to: 7,
    },
  ]);

  expect(
    shown(
      open('foo', {
        ...span(9, 9, null, 'bar.rs'),
        expansion: { span: span(1, 4) },
      })
    )
  ).toMatchObject([{ from: 0, to: 3 }]);

  expect(shown(open('foo', span(1, 4, null, 'bar.rs')))).toEqual([]);
});

test('diagnostics for other code are ignored', () => {
  const view = new EditorView({ doc: 'foo', extensions: [edits] });

  showDiagnostics(view, 'bar', [
    {
      children: [],
      code: null,
      level: 'error',
      message: 'foo',
      rendered: null,
      spans: [span(1, 4)],
    },
  ]);

  expect(shown(view)).toEqual([]);
});

test('fixes', () => {
  const view = open('foo(a)', span(1, 4), [
    'baz',
    span(1, 4, 'bar'),
    span(6, 6, ', b'),
  ]);

  view.dispatch({ changes: { from: 0, insert: 'x ' } });

  const [{ actions, from, to }] = shown(view);

  expect(actions!.map(({ name }) => name)).toEqual(['baz']);

  actions![0].apply(view, from, to);

  expect(view.state.doc.toString()).toBe('x bar(a, b)');
  expect(shown(view)).toEqual([]);
});

test('alternative fixes are offered separately', () => {
  const view = open('foo', span(1, 4), [
    'baz',
    span(1, 1, 'use a;\n'),
    span(1, 1, 'use b;\n'),
  ]);

  const [{ actions, from, to }] = shown(view);

  expect(actions!.map(({ name }) => name)).toEqual([
    'baz: use a;',
    'baz: use b;',
  ]);

  actions![1].apply(view, from, to);

  expect(view.state.doc.toString()).toBe('use b;\nfoo');
});

test('fixes with placeholders are not offered', () => {
  expect(
    shown(
      open('foo', span(1, 4), [
        'baz',
        { ...span(1, 4, 'bar'), suggestion_applicability: 'HasPlaceholders' },
      ])
    )
  ).toMatchObject([{ actions: [] }]);
});
