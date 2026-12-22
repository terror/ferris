import { AnsiDecoder, type Segment } from '@/lib/ansi';
import { Store } from '@/lib/store';

export type Outcome =
  | { code: number; kind: 'exit' }
  | {
      kind:
        | 'busy'
        | 'disconnected'
        | 'error'
        | 'output-limit'
        | 'stopped'
        | 'timeout';
    };

interface Snapshot {
  duration: number;
  outcome: Outcome | undefined;
  running: boolean;
  segments: Segment[];
}

export class Runner extends Store<Snapshot> {
  private socket: WebSocket | undefined;

  private started = 0;

  constructor(private readonly url: string) {
    super({ duration: 0, outcome: undefined, running: false, segments: [] });
  }

  private append(added: Segment[]): void {
    const segments = [...this.snapshot.segments];

    for (const { style, text } of added) {
      const last = segments.at(-1);

      if (last?.style === style) {
        segments[segments.length - 1] = { style, text: last.text + text };
      } else {
        segments.push({ style, text });
      }
    }

    this.update({ segments });
  }

  readonly closeInput = (): void => {
    this.send({ kind: 'eof' });
  };

  private finish(outcome: Outcome): void {
    const { socket } = this;

    this.socket = undefined;

    socket?.close();

    this.update({
      duration: performance.now() - this.started,
      outcome,
      running: false,
    });
  }

  readonly input = (data: string): void => {
    if (this.send({ data, kind: 'stdin' })) {
      this.append([{ style: { dim: true }, text: data }]);
    }
  };

  readonly run = (code: string): void => {
    this.socket?.close();

    const socket = new WebSocket(this.url);

    const decoders = [new AnsiDecoder(), new AnsiDecoder()];

    socket.binaryType = 'arraybuffer';

    socket.addEventListener('close', () => {
      if (this.socket === socket) {
        this.finish({ kind: 'disconnected' });
      }
    });

    socket.addEventListener(
      'message',
      ({ data }: MessageEvent<ArrayBuffer | string>) => {
        if (this.socket !== socket) {
          return;
        }

        if (typeof data === 'string') {
          this.finish(JSON.parse(data) as Outcome);
        } else {
          const bytes = new Uint8Array(data);

          this.append(decoders[bytes[0]].decode(bytes.subarray(1)));
        }
      }
    );

    socket.addEventListener('open', () => {
      socket.send(JSON.stringify({ code, kind: 'run' }));
    });

    this.socket = socket;

    this.started = performance.now();

    this.update({ outcome: undefined, running: true, segments: [] });
  };

  private send(message: object): boolean {
    if (this.socket?.readyState !== WebSocket.OPEN) {
      return false;
    }

    this.socket.send(JSON.stringify(message));

    return true;
  }

  readonly stop = (): void => {
    if (this.socket) {
      this.finish({ kind: 'stopped' });
    }
  };
}
