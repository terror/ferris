import type { Outcome, ServerMessage } from '@/lib/bindings';

export type RunOutcome = Outcome | { kind: 'disconnected' | 'stopped' };

interface Active {
  kind: 'compiling' | 'connecting' | 'running' | 'starting' | 'waiting';
  since: number;
}

export interface Finished {
  compiled: boolean;
  duration: number;
  kind: 'finished';
  outcome: RunOutcome;
}

export type RunState = Active | Finished | { kind: 'idle' };

export type RunEvent =
  | Exclude<ServerMessage, { kind: 'finished' }>
  | { kind: 'finished'; outcome: RunOutcome };

export function isActive(state: RunState): state is Active {
  return state.kind !== 'finished' && state.kind !== 'idle';
}

export function advance(
  state: RunState,
  event: RunEvent,
  now: number
): RunState {
  if (!isActive(state)) {
    return state;
  }

  const { since } = state;

  switch (event.kind) {
    case 'compiled':
      return { kind: 'running', since };
    case 'finished':
      return {
        compiled: state.kind === 'running',
        duration: now - since,
        kind: 'finished',
        outcome: event.outcome,
      };
    case 'started':
      return { kind: 'compiling', since: now };
    case 'starting':
    case 'waiting':
      return { kind: event.kind, since };
  }
}
