import { advance, type RunEvent, type RunState } from '@/lib/run-state';
import { expect, test } from 'bun:test';

function finished(compiled: boolean, duration: number): RunState {
  return {
    compiled,
    duration,
    kind: 'finished',
    outcome: { code: 0, kind: 'exit' },
  };
}

test('runs advance', () => {
  const exit: RunEvent = {
    kind: 'finished',
    outcome: { code: 0, kind: 'exit' },
  };

  const cases: [RunState, RunEvent, RunState][] = [
    [
      { kind: 'connecting', since: 1 },
      { kind: 'waiting' },
      { kind: 'waiting', since: 1 },
    ],
    [
      { kind: 'waiting', since: 1 },
      { kind: 'starting' },
      { kind: 'starting', since: 1 },
    ],
    [
      { kind: 'starting', since: 1 },
      { kind: 'started' },
      { kind: 'compiling', since: 5 },
    ],
    [
      { kind: 'compiling', since: 2 },
      { kind: 'compiled' },
      { kind: 'running', since: 2 },
    ],
    [{ kind: 'compiling', since: 2 }, exit, finished(false, 3)],
    [{ kind: 'running', since: 2 }, exit, finished(true, 3)],
    [finished(true, 3), { kind: 'started' }, finished(true, 3)],
    [{ kind: 'idle' }, exit, { kind: 'idle' }],
  ];

  for (const [state, event, expected] of cases) {
    expect(advance(state, event, 5)).toEqual(expected);
  }
});
