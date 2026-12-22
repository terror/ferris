import type { Runner, Task } from '@/lib/runner';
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

const PENDING = {
  starting: 'Starting up, this can take a few seconds…',
  waiting: 'Waiting for a turn…',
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

export function describe({
  compiled,
  duration,
  outcome,
  pending,
  running,
  task,
}: ReturnType<Runner['getSnapshot']>): string {
  if (pending) {
    return PENDING[pending];
  }

  if (running) {
    return compiled || task === 'clippy' || task === 'format'
      ? PROGRESS[task]
      : 'Compiling…';
  }

  if (!outcome) {
    return `Press ${runShortcut} to run`;
  }

  const seconds = `${(duration / 1000).toFixed(2)} s`;

  if (outcome.kind !== 'exit') {
    return `${OUTCOMES[outcome.kind]} · ${seconds}`;
  }

  const { code } = outcome;

  if (code === 0) {
    return `${SUCCESSES[task]} · ${seconds}`;
  }

  if (code === SIGKILL) {
    return `Killed, probably out of memory · ${seconds}`;
  }

  if (!compiled) {
    return `Compilation failed · ${seconds}`;
  }

  return task === 'run'
    ? `Exited with code ${code} · ${seconds}`
    : `${FAILURES[task]} · ${seconds}`;
}
