import { Checker } from '@/lib/checker';
import { waitFor } from '@testing-library/react';
import { serve } from 'bun';
import { expect, test } from 'bun:test';

const DIAGNOSTIC = {
  children: [],
  code: null,
  level: 'error',
  message: 'foo',
  rendered: null,
  spans: [],
};

function start(respond: (code: string, count: number) => 'close' | 'reply') {
  const codes: string[] = [];

  const server = serve({
    fetch: (request, server) =>
      server.upgrade(request) ? undefined : new Response(),
    port: 0,
    websocket: {
      message(socket, message) {
        const { code } = JSON.parse(message.toString());

        codes.push(code);

        if (respond(code, codes.length) === 'close') {
          socket.close();
        } else {
          socket.send(JSON.stringify({ diagnostics: [DIAGNOSTIC] }));
        }
      },
    },
  });

  return {
    checker: new Checker(`ws://127.0.0.1:${server.port}`),
    codes,
    server,
  };
}

test('only the latest edit is checked', async () => {
  const { checker, codes, server } = start(() => 'reply');

  using _ = server;

  checker.edit('foo');
  checker.edit('bar');

  await waitFor(() => {
    expect(checker.getSnapshot()).toEqual({
      checked: { diagnostics: [DIAGNOSTIC], source: 'bar' },
    });
  });

  expect(codes).toEqual(['bar']);

  checker.stop();

  expect(checker.getSnapshot()).toEqual({ checked: undefined });
});

test('sessions that end are replaced', async () => {
  const { checker, codes, server } = start((_code, count) =>
    count === 2 ? 'close' : 'reply'
  );

  using _ = server;

  checker.edit('foo');

  await waitFor(() => {
    expect(checker.getSnapshot().checked?.source).toBe('foo');
  });

  checker.edit('bar');

  await waitFor(() => {
    expect(checker.getSnapshot().checked?.source).toBe('bar');
  });

  expect(codes).toEqual(['foo', 'bar', 'bar']);

  checker.stop();
});
