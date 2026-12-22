import { AnsiDecoder, type Segment } from '@/lib/ansi';
import type { CompilerDiagnostic } from '@/lib/diagnostics';
import { Store } from '@/lib/store';

const Stream = { Diagnostic: 2, Stderr: 1, Stdout: 0 };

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

export type Task = 'clippy' | 'format' | 'run' | 'test';

interface Snapshot {
  compiled: boolean;
  diagnostics: CompilerDiagnostic[];
  duration: number;
  outcome: Outcome | undefined;
  running: boolean;
  segments: Segment[];
  source: string;
  task: Task;
}

export class Runner extends Store<Snapshot> {
  private socket: WebSocket | undefined;

  private started = 0;

  constructor(private readonly url: string) {
    super({
      compiled: false,
      diagnostics: [],
      duration: 0,
      outcome: undefined,
      running: false,
      segments: [],
      source: '',
      task: 'run',
    });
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

  readonly format = (
    code: string,
    onFormatted: (formatted: string) => void
  ): void => {
    const formatted = new TextDecoder();

    let text = '';

    let failed = false;

    this.start('format', code, {
      onExit: (code) => {
        if (code === 0) {
          onFormatted(text);
        }
      },
      onStderr: (segments) => {
        if (!failed) {
          failed = true;
          this.update({ segments: [] });
        }

        this.append(segments);
      },
      onStdout: (bytes) => {
        text += formatted.decode(bytes, { stream: true });
      },
    });
  };

  readonly input = (data: string): void => {
    if (this.send({ data, kind: 'stdin' })) {
      this.append([{ style: { dim: true }, text: data }]);
    }
  };

  readonly run = (task: Exclude<Task, 'format'>, code: string): void => {
    const stdout = new AnsiDecoder();

    this.update({ diagnostics: [], segments: [], source: code });

    this.start(task, code, {
      onStderr: (segments) => {
        this.append(segments);
      },
      onStdout: (bytes) => {
        this.append(stdout.decode(bytes));
      },
    });
  };

  private send(message: object): boolean {
    if (this.socket?.readyState !== WebSocket.OPEN) {
      return false;
    }

    this.socket.send(JSON.stringify(message));

    return true;
  }

  private start(
    task: Task,
    code: string,
    {
      onExit,
      onStderr,
      onStdout,
    }: {
      onExit?: (code: number) => void;
      onStderr: (segments: Segment[]) => void;
      onStdout: (bytes: Uint8Array) => void;
    }
  ): void {
    this.socket?.close();

    const socket = new WebSocket(this.url);

    const stderr = new AnsiDecoder();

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
          const message = JSON.parse(data) as Outcome | { kind: 'compiled' };

          if (message.kind === 'compiled') {
            this.update({ compiled: true });
            return;
          }

          this.finish(message);

          if (message.kind === 'exit') {
            onExit?.(message.code);
          }

          return;
        }

        const bytes = new Uint8Array(data);

        const payload = bytes.subarray(1);

        switch (bytes[0]) {
          case Stream.Diagnostic: {
            const diagnostic = JSON.parse(
              new TextDecoder().decode(payload)
            ) as CompilerDiagnostic;

            this.update({
              diagnostics: [...this.snapshot.diagnostics, diagnostic],
            });

            onStderr(stderr.parse(diagnostic.rendered ?? ''));

            break;
          }
          case Stream.Stderr:
            onStderr(stderr.decode(payload));
            break;
          case Stream.Stdout:
            onStdout(payload);
            break;
        }
      }
    );

    socket.addEventListener('open', () => {
      socket.send(JSON.stringify({ code, kind: 'run', task }));
    });

    this.socket = socket;

    this.started = performance.now();

    this.update({ compiled: false, outcome: undefined, running: true, task });
  }

  readonly stop = (): void => {
    if (this.socket) {
      this.finish({ kind: 'stopped' });
    }
  };
}
