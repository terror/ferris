import type { Task } from '@/lib/bindings';
import type { RunOutcome, RunState } from '@/lib/run-state';
import { runShortcut } from '@/lib/shortcuts';
import { describe } from '@/lib/status';
import { expect, test } from 'bun:test';

function finished(outcome: RunOutcome, compiled = true): RunState {
  return { compiled, duration: 1500, kind: 'finished', outcome };
}

test('states are described', () => {
  const cases: [RunState, Task, string][] = [
    [{ kind: 'idle' }, 'run', `Press ${runShortcut} to run`],
    [{ kind: 'connecting', since: 0 }, 'run', 'Compiling…'],
    [{ kind: 'compiling', since: 0 }, 'clippy', 'Checking…'],
    [{ kind: 'running', since: 0 }, 'run', 'Running…'],
    [
      { kind: 'starting', since: 0 },
      'run',
      'Starting up, this can take a few seconds…',
    ],
    [{ kind: 'waiting', since: 0 }, 'run', 'Waiting for a turn…'],
    [finished({ code: 0, kind: 'exit' }), 'test', 'Tests passed · 1.50 s'],
    [finished({ code: 1, kind: 'exit' }), 'test', 'Tests failed · 1.50 s'],
    [finished({ code: 1, kind: 'exit' }), 'run', 'Exited with code 1 · 1.50 s'],
    [
      finished({ code: 1, kind: 'exit' }, false),
      'run',
      'Compilation failed · 1.50 s',
    ],
    [
      finished({ code: 137, kind: 'exit' }),
      'run',
      'Killed, probably out of memory · 1.50 s',
    ],
    [finished({ kind: 'timeout' }), 'run', 'Timed out · 1.50 s'],
  ];

  for (const [state, task, expected] of cases) {
    expect(describe(state, task)).toBe(expected);
  }
});
