import type { CheckRequest, CheckResponse } from '@/lib/bindings';
import type { CompilerDiagnostic } from '@/lib/diagnostics';
import { Store } from '@/lib/store';

const DELAY = 400;

const REST = 30_000;

export interface Checked {
  diagnostics: CompilerDiagnostic[];
  source: string;
}

type State =
  | { code: string; kind: 'checking'; proven: boolean; socket: WebSocket }
  | { kind: 'connecting'; socket: WebSocket }
  | { kind: 'idle' }
  | { kind: 'ready'; proven: boolean; socket: WebSocket }
  | { kind: 'resting'; timeout: Timer };

type Timer = ReturnType<typeof setTimeout>;

export class Checker extends Store<{ checked: Checked | undefined }> {
  private due: string | undefined;

  private latest: string | undefined;

  private pause: Timer | undefined;

  private state: State = { kind: 'idle' };

  constructor(private readonly url: string) {
    super({ checked: undefined });
  }

  private advance(): void {
    const { due, state } = this;

    if (due === undefined) {
      return;
    }

    switch (state.kind) {
      case 'checking':
      case 'connecting':
      case 'resting':
        break;
      case 'idle':
        this.connect();
        break;
      case 'ready': {
        const { proven, socket } = state;

        this.due = undefined;

        this.state = { code: due, kind: 'checking', proven, socket };

        socket.send(JSON.stringify({ code: due } satisfies CheckRequest));

        break;
      }
    }
  }

  private connect(): void {
    const socket = new WebSocket(this.url);

    this.state = { kind: 'connecting', socket };

    socket.addEventListener('close', () => {
      this.disconnected(socket);
    });

    socket.addEventListener('message', ({ data }: MessageEvent<string>) => {
      this.receive(socket, JSON.parse(data) as CheckResponse);
    });

    socket.addEventListener('open', () => {
      if (this.owns(socket)) {
        this.state = { kind: 'ready', proven: false, socket };
        this.advance();
      }
    });
  }

  private disconnected(socket: WebSocket): void {
    if (!this.owns(socket)) {
      return;
    }

    const { state } = this;

    if (state.kind === 'checking' && state.code === this.latest) {
      this.due = state.code;
    }

    if (state.kind === 'ready' || (state.kind === 'checking' && state.proven)) {
      this.state = { kind: 'idle' };
      this.advance();
      return;
    }

    this.state = {
      kind: 'resting',
      timeout: setTimeout(() => {
        this.state = { kind: 'idle' };
        this.advance();
      }, REST),
    };
  }

  readonly edit = (code: string): void => {
    this.skip();

    this.latest = code;

    this.pause = setTimeout(() => {
      this.due = code;
      this.advance();
    }, DELAY);
  };

  private owns(socket: WebSocket): boolean {
    return 'socket' in this.state && this.state.socket === socket;
  }

  private receive(socket: WebSocket, { diagnostics }: CheckResponse): void {
    const { state } = this;

    if (state.kind !== 'checking' || state.socket !== socket) {
      return;
    }

    this.state = { kind: 'ready', proven: true, socket };

    if (state.code === this.latest) {
      this.update({ checked: { diagnostics, source: state.code } });
    }

    this.advance();
  }

  readonly skip = (): void => {
    clearTimeout(this.pause);

    this.due = undefined;

    this.latest = undefined;
  };

  readonly stop = (): void => {
    const { state } = this;

    this.skip();

    this.state = { kind: 'idle' };

    if (state.kind === 'resting') {
      clearTimeout(state.timeout);
    } else if (state.kind !== 'idle') {
      state.socket.close();
    }

    this.update({ checked: undefined });
  };
}
