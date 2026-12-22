import { replaceCode } from '@/lib/editor';
import { EditorView } from '@codemirror/view';
import { expect, test } from 'bun:test';

test('replacing code keeps the cursor on its line', () => {
  const view = new EditorView({
    doc: 'foo\n  bar\nbaz',
    selection: { anchor: 8 },
  });

  replaceCode(view, 'foo', 'bar');

  expect(view.state.doc.toString()).toBe('foo\n  bar\nbaz');

  replaceCode(view, 'foo\n  bar\nbaz', 'foo;\nbar;\nbaz');

  expect(view.state.doc.toString()).toBe('foo;\nbar;\nbaz');
  expect(view.state.selection.main.head).toBe(9);
});
