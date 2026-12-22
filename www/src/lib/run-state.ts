export type Outcome =
  | { code: number; kind: 'exit' }
  | {
      kind:
        | 'busy'
        | 'disconnected'
        | 'error'
        | 'exhausted'
        | 'output-limit'
        | 'rate-limited'
        | 'stopped'
        | 'timeout';
    };

interface Active {
  kind: 'compiling' | 'connecting' | 'running' | 'starting' | 'waiting';
  since: number;
}

export interface Finished {
  compiled: boolean;
  duration: number;
  kind: 'finished';
  outcome: Outcome;
}

export type RunState = Active | Finished | { kind: 'idle' };

export type RunEvent =
  | { kind: 'compiled' | 'started' | 'starting' | 'waiting' }
  | { kind: 'finished'; outcome: Outcome };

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
