import { App } from '@/app';
import { Checker } from '@/lib/checker';
import { Navigation } from '@/lib/navigation';
import { Runner } from '@/lib/runner';
import { diagnosticCount } from '@codemirror/lint';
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
import { afterEach, expect, spyOn, test } from 'bun:test';

const navigations: Navigation[] = [];

function open(url = 'ws://127.0.0.1:1') {
  const runner = new Runner(url);

  const navigation = new Navigation(runner);

  navigations.push(navigation);

  return render(
    <App
      checker={new Checker(`${url}/check`)}
      navigation={navigation}
      runner={runner}
    />
  );
}

function respond(...responses: Response[]) {
  return spyOn(globalThis, 'fetch').mockImplementation(
    Object.assign(
      async () => Promise.resolve(responses.shift() ?? Response.error()),
      { preconnect: () => {} }
    )
  );
}

afterEach(() => {
  cleanup();

  for (const navigation of navigations.splice(0)) {
    navigation.destroy();
  }

  history.replaceState(null, '', '/');
  localStorage.clear();
  delete document.documentElement.dataset.theme;
});

async function replace(insert: string) {
  const view = EditorView.findFromDOM(await screen.findByLabelText('Code'))!;

  act(() => {
    view.dispatch({
      changes: { from: 0, insert, to: view.state.doc.length },
    });
  });
}

test('drafts are restored', async () => {
  const { unmount } = open();

  const view = EditorView.findFromDOM(await screen.findByLabelText('Code'))!;

  expect(view.state.doc.toString()).toBe(
    'fn main() {\n    println!("Hello, world!");\n}\n'
  );

  await replace('foo');

  unmount();

  open();

  expect((await screen.findByLabelText('Code')).textContent).toBe('foo');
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
          socket.send(
            JSON.stringify({
              execution: null,
              kind: 'finished',
              outcome: { code: 0, kind: 'exit' },
            })
          );
        } else if (value.kind === 'run') {
          socket.send(JSON.stringify({ kind: 'started' }));
          socket.send(
            new TextEncoder().encode(
              `\u0002${JSON.stringify({ children: [], code: null, level: 'warning', message: 'bob', rendered: 'bob\n', spans: [] })}`
            )
          );
          socket.send(JSON.stringify({ kind: 'compiled' }));
          socket.send(new TextEncoder().encode('\u0000bar\n'));
        } else if (value.kind === 'eof') {
          socket.send(
            JSON.stringify({
              execution: 'bob',
              kind: 'finished',
              outcome: { code: 2, kind: 'exit' },
            })
          );
        }
      },
    },
  });

  open(`ws://127.0.0.1:${server.port}`);

  await replace('foo');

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

test('snippets can be shared, edited, reset, and reopened', async () => {
  using server = serve({
    fetch: (request, server) =>
      server.upgrade(request) ? undefined : new Response(),
    port: 0,
    websocket: {
      message(socket) {
        socket.send(new TextEncoder().encode('\u0000bar\n'));
        socket.send(
          JSON.stringify({
            execution: 'bob',
            kind: 'finished',
            outcome: { code: 0, kind: 'exit' },
          })
        );
      },
    },
  });

  using request = respond(
    new Response(null, { status: 404 }),
    new Response('baz'),
    Response.json({
      code: 'foo',
      execution: {
        compiled: true,
        duration: 1500,
        outcome: { code: 0, kind: 'exit' },
        output: [{ data: btoa('bar\n'), stream: 'stdout' }],
        task: 'run',
      },
    })
  );

  const { unmount } = open(`ws://127.0.0.1:${server.port}`);

  await replace('foo');

  fireEvent.click(screen.getByRole('button', { name: 'Run' }));

  await screen.findByText('bar');

  fireEvent.click(await screen.findByRole('button', { name: 'Share' }));

  fireEvent.click(
    await screen.findByRole('button', { name: 'Run again to share' })
  );

  await waitFor(() => {
    expect(location.pathname).toBe('/s/baz');
  });

  expect(request).toHaveBeenLastCalledWith('/api/snippets', {
    body: JSON.stringify({ code: 'foo', execution: 'bob' }),
    headers: { 'content-type': 'application/json' },
    method: 'POST',
  });

  await replace('bob');

  fireEvent.click(screen.getByRole('button', { name: 'Reset' }));

  expect(screen.getByLabelText('Code').textContent).toBe('foo');
  expect(screen.queryByRole('button', { name: 'Reset' })).toBeNull();

  unmount();

  open();

  await screen.findByText('bar');

  expect(screen.getByLabelText('Code').textContent).toBe('foo');
  expect(screen.getByRole('status').textContent).toBe('Finished · 1.50 s');

  expect(request).toHaveBeenLastCalledWith('/api/snippets/baz');
});

test('missing snippets are reported', async () => {
  using request = respond(new Response(null, { status: 404 }));

  history.replaceState(null, '', '/s/foo');

  open();

  await screen.findByText('This snippet doesn’t exist.');

  expect(request).toHaveBeenLastCalledWith('/api/snippets/foo');
});

test('gists can be imported', async () => {
  using request = respond(
    Response.json({
      files: {
        bar: { content: 'bar', language: 'Text', truncated: false },
        baz: { content: 'baz', language: 'Rust', truncated: false },
      },
    })
  );

  open();

  await replace('foo');

  await replace('https://gist.github.com/0123456789abcdef0123');

  await waitFor(() => {
    expect(screen.getByLabelText('Code').textContent).toBe('baz');
  });

  expect(location.search).toBe('?gist=0123456789abcdef0123');

  expect(request).toHaveBeenLastCalledWith(
    'https://api.github.com/gists/0123456789abcdef0123'
  );

  expect(localStorage.getItem('draft')).toBe('"foo"');
});

test('snippets can be embedded', async () => {
  using _ = respond(Response.json({ code: 'foo', execution: null }));

  history.replaceState(null, '', '/e/bar');

  open();

  const link = await screen.findByRole('link', { name: 'Open in Ferris' });

  expect(link.getAttribute('href')).toBe('/s/bar');

  fireEvent.pointerEnter(screen.getByText('foo'));

  await screen.findByLabelText('Code');

  await replace('baz');

  fireEvent.click(screen.getByRole('button', { name: 'Reset' }));

  expect(screen.getByLabelText('Code').textContent).toBe('foo');
  expect(localStorage.length).toBe(0);
});

test('code is checked as it is typed', async () => {
  using server = serve({
    fetch: (request, server) =>
      server.upgrade(request) ? undefined : new Response(),
    port: 0,
    websocket: {
      message(socket) {
        socket.send(
          JSON.stringify({
            diagnostics: [
              {
                children: [],
                code: null,
                level: 'error',
                message: 'bar',
                rendered: null,
                spans: [
                  {
                    column_end: 4,
                    column_start: 1,
                    expansion: null,
                    file_name: 'main.rs',
                    is_primary: true,
                    label: null,
                    line_end: 1,
                    line_start: 1,
                    suggested_replacement: null,
                    suggestion_applicability: null,
                  },
                ],
              },
            ],
          })
        );
      },
    },
  });

  open(`ws://127.0.0.1:${server.port}`);

  await replace('foo');

  const view = EditorView.findFromDOM(screen.getByLabelText('Code'))!;

  await waitFor(() => {
    expect(diagnosticCount(view.state)).toBe(1);
  });
});

test('panes can be resized', async () => {
  using _ = spyOn(
    HTMLElement.prototype,
    'getBoundingClientRect'
  ).mockReturnValue(new DOMRect(0, 0, 1000, 500));

  const { unmount } = open();

  const handle = await screen.findByRole('separator', {
    name: 'Resize output',
  });

  expect(handle.getAttribute('aria-valuenow')).toBe('50');

  fireEvent.pointerDown(handle, { clientX: 502, pointerId: 1 });
  fireEvent.pointerMove(handle, { clientX: 602, pointerId: 1 });
  fireEvent.pointerUp(handle, { clientX: 602, pointerId: 1 });
  fireEvent.pointerMove(handle, { clientX: 700, pointerId: 1 });

  expect(handle.getAttribute('aria-valuenow')).toBe('60');

  fireEvent.keyDown(handle, { key: 'ArrowLeft' });

  unmount();

  open();

  const reopened = await screen.findByRole('separator', {
    name: 'Resize output',
  });

  expect(reopened.getAttribute('aria-valuenow')).toBe('58');

  fireEvent.doubleClick(reopened);

  expect(reopened.getAttribute('aria-valuenow')).toBe('50');
});

test('theme can be toggled', async () => {
  open();

  fireEvent.click(
    await screen.findByRole('button', { name: 'Use dark theme' })
  );

  expect(document.documentElement.dataset.theme).toBe('dark');
  expect(localStorage.getItem('theme')).toBe('dark');

  fireEvent.click(screen.getByRole('button', { name: 'Use light theme' }));

  expect(document.documentElement.dataset.theme).toBe('light');
  expect(localStorage.getItem('theme')).toBe('light');
});
