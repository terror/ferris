import type { Task } from '@/lib/bindings';
import type { Finished, RunState } from '@/lib/run-state';
import { runShortcut } from '@/lib/shortcuts';

const FAILURES: Record<Exclude<Task, 'run'>, string> = {
  assembly: 'Assembly failed',
  clippy: 'Clippy failed',
  expand: 'Expansion failed',
  format: 'Formatting failed',
  miri: 'Miri found a problem',
  test: 'Tests failed',
};

const OUTCOMES = {
  busy: 'The server is busy, try again in a moment',
  disconnected: 'Lost connection to the server',
  error: 'The sandbox is unavailable',
  exhausted: 'Ferris has used up its running time for this month',
  'output-limit': 'Stopped after too much output',
  'rate-limited': 'Too many runs, try again in a moment',
  stopped: 'Stopped',
  timeout: 'Timed out',
};

const PROGRESS: Record<Task, string> = {
  assembly: 'Assembling…',
  clippy: 'Checking…',
  expand: 'Expanding…',
  format: 'Formatting…',
  miri: 'Running with Miri…',
  run: 'Running…',
  test: 'Testing…',
};

const SIGKILL = 137;

const SUCCESSES: Record<Task, string> = {
  assembly: 'Assembled',
  clippy: 'Clippy finished',
  expand: 'Expanded',
  format: 'Formatted',
  miri: 'Miri finished',
  run: 'Finished',
  test: 'Tests passed',
};

function describeOutcome({ compiled, outcome }: Finished, task: Task): string {
  if (outcome.kind !== 'exit') {
    return OUTCOMES[outcome.kind];
  }

  const { code } = outcome;

  if (code === 0) {
    return SUCCESSES[task];
  }

  if (code === SIGKILL) {
    return 'Killed, probably out of memory';
  }

  if (!compiled) {
    return 'Compilation failed';
  }

  return task === 'run' ? `Exited with code ${code}` : FAILURES[task];
}

export function describe(state: RunState, task: Task): string {
  switch (state.kind) {
    case 'compiling':
    case 'connecting':
      return task === 'clippy' || task === 'format'
        ? PROGRESS[task]
        : 'Compiling…';
    case 'finished':
      return `${describeOutcome(state, task)} · ${(state.duration / 1000).toFixed(2)} s`;
    case 'idle':
      return `Press ${runShortcut} to run`;
    case 'running':
      return PROGRESS[task];
    case 'starting':
      return 'Starting up, this can take a few seconds…';
    case 'waiting':
      return 'Waiting for a turn…';
  }
}
