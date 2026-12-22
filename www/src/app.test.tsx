import { App } from '@/app';
import { EditorView } from '@codemirror/view';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, test } from 'bun:test';

afterEach(() => {
  cleanup();
  localStorage.clear();
  delete document.documentElement.dataset.theme;
});

test('drafts are restored', () => {
  const { unmount } = render(<App />);

  const view = EditorView.findFromDOM(screen.getByLabelText('Code'))!;

  expect(view.state.doc.toString()).toBe(
    'fn main() {\n    println!("Hello, world!");\n}\n'
  );

  view.dispatch({
    changes: { from: 0, insert: 'foo', to: view.state.doc.length },
  });

  unmount();

  render(<App />);

  expect(screen.getByLabelText('Code').textContent).toBe('foo');
});

test('theme can be toggled', () => {
  render(<App />);

  fireEvent.click(screen.getByRole('button', { name: 'Use dark theme' }));

  expect(document.documentElement.dataset.theme).toBe('dark');
  expect(localStorage.getItem('theme')).toBe('dark');

  fireEvent.click(screen.getByRole('button', { name: 'Use light theme' }));

  expect(document.documentElement.dataset.theme).toBe('light');
  expect(localStorage.getItem('theme')).toBe('light');
});
