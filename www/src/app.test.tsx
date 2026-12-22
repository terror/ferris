import { App } from '@/app';
import { Runner } from '@/lib/runner';
import { EditorView } from '@codemirror/view';
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from '@testing-library/react';
import { serve } from 'bun';
import { afterEach, expect, test } from 'bun:test';

const idle = new Runner('ws://127.0.0.1:1');

afterEach(() => {
  cleanup();
  localStorage.clear();
  delete document.documentElement.dataset.theme;
});

function replace(insert: string) {
  const view = EditorView.findFromDOM(screen.getByLabelText('Code'))!;

  act(() => {
    view.dispatch({
      changes: { from: 0, insert, to: view.state.doc.length },
    });
  });
}

test('drafts are restored', () => {
  const { unmount } = render(<App runner={idle} />);

  const view = EditorView.findFromDOM(screen.getByLabelText('Code'))!;

  expect(view.state.doc.toString()).toBe(
    'fn main() {\n    println!("Hello, world!");\n}\n'
  );

  replace('foo');

  unmount();

  render(<App runner={idle} />);

  expect(screen.getByLabelText('Code').textContent).toBe('foo');
});

test('programs can be run, given input, stopped, and formatted', async () => {
  const messages: unknown[] = [];

  using server = serve({
    fetch: (request, server) =>
      server.upgrade(request) ? undefined : new Response(),
    port: 0,
    websocket: {
      message(socket, message) {
        const value = JSON.parse(message.toString());

        messages.push(value);

        if (value.task === 'format') {
          socket.send(new TextEncoder().encode('\u0000formatted'));
          socket.send(JSON.stringify({ code: 0, kind: 'exit' }));
        } else if (value.kind === 'run') {
          socket.send(
            new TextEncoder().encode(
              `\u0002${JSON.stringify({ children: [], code: null, level: 'warning', message: 'bob', rendered: 'bob\n', spans: [] })}`
            )
          );
          socket.send(JSON.stringify({ kind: 'compiled' }));
          socket.send(new TextEncoder().encode('\u0000bar\n'));
        } else if (value.kind === 'eof') {
          socket.send(JSON.stringify({ code: 2, kind: 'exit' }));
        }
      },
    },
  });

  render(<App runner={new Runner(`ws://127.0.0.1:${server.port}`)} />);

  replace('foo');

  fireEvent.click(screen.getByRole('button', { name: 'Run' }));

  await screen.findByText('bar');

  expect(screen.getByText('bob').textContent).toBe('bob\n');

  fireEvent.change(screen.getByLabelText('Standard input'), {
    target: { value: 'baz' },
  });

  fireEvent.submit(screen.getByLabelText('Standard input'));

  expect(screen.getByText('baz').textContent).toBe('baz\n');

  fireEvent.click(screen.getByRole('button', { name: 'End input' }));

  await waitFor(() => {
    expect(screen.getByRole('status').textContent).toMatch(
      /^Exited with code 2 · \d+\.\d\d s$/
    );
  });

  expect(messages).toEqual([
    { code: 'foo', kind: 'run', task: 'run' },
    { data: 'baz\n', kind: 'stdin' },
    { kind: 'eof' },
  ]);

  fireEvent.keyDown(screen.getByLabelText('Code'), {
    ctrlKey: true,
    key: 'Enter',
  });

  await screen.findByText('bar');

  fireEvent.click(screen.getByRole('button', { name: 'Stop' }));

  expect(screen.getByRole('status').textContent).toMatch(
    /^Stopped · \d+\.\d\d s$/
  );

  fireEvent.click(screen.getByRole('button', { name: 'Format' }));

  await waitFor(() => {
    expect(screen.getByLabelText('Code').textContent).toBe('formatted');
  });

  expect(screen.getByRole('status').textContent).toMatch(
    /^Formatted · \d+\.\d\d s$/
  );
});

test('theme can be toggled', () => {
  render(<App runner={idle} />);

  fireEvent.click(screen.getByRole('button', { name: 'Use dark theme' }));

  expect(document.documentElement.dataset.theme).toBe('dark');
  expect(localStorage.getItem('theme')).toBe('dark');

  fireEvent.click(screen.getByRole('button', { name: 'Use light theme' }));

  expect(document.documentElement.dataset.theme).toBe('light');
  expect(localStorage.getItem('theme')).toBe('light');
});
