import { AnsiParser, type Segment } from '@/lib/ansi';
import type { CompilerDiagnostic } from '@/lib/diagnostics';
import { Store } from '@/lib/store';

const STREAMS = ['stdout', 'stderr', 'diagnostic'] as const;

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

export type Task =
  | 'assembly'
  | 'clippy'
  | 'expand'
  | 'format'
  | 'miri'
  | 'run'
  | 'test';

type Stream = (typeof STREAMS)[number] | 'stdin';

interface Output {
  data: string;
  stream: Stream;
}

export interface Execution {
  compiled: boolean;
  duration: number;
  outcome: Outcome;
  output: Output[];
  task: Task;
}

interface Snapshot {
  compiled: boolean;
  diagnostics: CompilerDiagnostic[];
  duration: number;
  outcome: Outcome | undefined;
  pending: 'starting' | 'waiting' | undefined;
  running: boolean;
  segments: Segment[];
  source: string;
  task: Task;
}

const IDLE: Snapshot = {
  compiled: false,
  diagnostics: [],
  duration: 0,
  outcome: undefined,
  pending: undefined,
  running: false,
  segments: [],
  source: '',
  task: 'run',
};

function createDecoders() {
  return {
    diagnostic: new TextDecoder(),
    stderr: new TextDecoder(),
    stdin: new TextDecoder(),
    stdout: new TextDecoder(),
  };
}

function createParsers() {
  return { stderr: new AnsiParser(), stdout: new AnsiParser() };
}

export class Runner extends Store<Snapshot> {
  private decoders = createDecoders();

  private execution: string | null = null;

  private parsers = createParsers();

  private socket: WebSocket | undefined;

  private started = 0;

  constructor(private readonly url: string) {
    super(IDLE);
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

  private clear(): void {
    this.decoders = createDecoders();

    this.parsers = createParsers();

    this.update({ segments: [] });
  }

  readonly closeInput = (): void => {
    this.send({ kind: 'eof' });
  };

  readonly executionOf = (code: string): string | null =>
    this.snapshot.source === code ? this.execution : null;

  private finish(outcome: Outcome): void {
    const { socket } = this;

    this.socket = undefined;

    socket?.close();

    this.update({
      duration: performance.now() - this.started,
      outcome,
      pending: undefined,
      running: false,
    });
  }

  readonly format = (
    code: string,
    onFormatted: (formatted: string) => void
  ): void => {
    const decoder = new TextDecoder();

    let failed = false;

    let formatted = '';

    this.start('format', code, {
      onExit: (code) => {
        if (code === 0) {
          onFormatted(formatted);
        }
      },
      onOutput: (stream, bytes) => {
        if (stream === 'stdout') {
          formatted += decoder.decode(bytes, { stream: true });
          return;
        }

        if (!failed) {
          failed = true;
          this.clear();
        }

        this.show(stream, bytes);
      },
    });
  };

  readonly input = (data: string): void => {
    if (this.send({ data, kind: 'stdin' })) {
      this.show('stdin', new TextEncoder().encode(data));
    }
  };

  readonly restore = (code: string, execution: Execution | null): void => {
    const { socket } = this;

    this.socket = undefined;

    socket?.close();

    this.execution = null;

    this.clear();

    this.update({ ...IDLE, source: code });

    if (execution) {
      const { compiled, duration, outcome, output, task } = execution;

      for (const { data, stream } of output) {
        this.show(
          stream,
          Uint8Array.from(atob(data), (byte) => byte.codePointAt(0) ?? 0)
        );
      }

      this.update({ compiled, duration, outcome, task });
    }
  };

  readonly run = (task: Exclude<Task, 'format'>, code: string): void => {
    this.execution = null;

    this.clear();

    this.update({ diagnostics: [], source: code });

    this.start(task, code, {
      onOutput: (stream, bytes) => {
        this.show(stream, bytes);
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

  private show(stream: Stream, bytes: Uint8Array): void {
    const text = this.decoders[stream].decode(bytes, { stream: true });

    switch (stream) {
      case 'diagnostic': {
        const diagnostic = JSON.parse(text) as CompilerDiagnostic;

        this.update({
          diagnostics: [...this.snapshot.diagnostics, diagnostic],
        });

        this.append(this.parsers.stderr.parse(diagnostic.rendered ?? ''));

        break;
      }
      case 'stderr':
      case 'stdout':
        this.append(this.parsers[stream].parse(text));
        break;
      case 'stdin':
        this.append([{ style: { dim: true }, text }]);
        break;
    }
  }

  private start(
    task: Task,
    code: string,
    {
      onExit,
      onOutput,
    }: {
      onExit?: (code: number) => void;
      onOutput: (stream: Stream, bytes: Uint8Array) => void;
    }
  ): void {
    this.socket?.close();

    const socket = new WebSocket(this.url);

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

        if (typeof data !== 'string') {
          const bytes = new Uint8Array(data);

          onOutput(STREAMS[bytes[0]], bytes.subarray(1));

          return;
        }

        const message = JSON.parse(data) as
          | (Outcome & { execution: string | null })
          | { kind: 'compiled' }
          | { kind: 'started' }
          | { kind: 'starting' }
          | { kind: 'waiting' };

        if (message.kind === 'compiled') {
          this.update({ compiled: true });
          return;
        }

        if (message.kind === 'started') {
          this.started = performance.now();
          this.update({ pending: undefined });
          return;
        }

        if (message.kind === 'starting' || message.kind === 'waiting') {
          this.update({ pending: message.kind });
          return;
        }

        const { execution, ...outcome } = message;

        if (task !== 'format') {
          this.execution = execution;
        }

        this.finish(outcome);

        if (outcome.kind === 'exit') {
          onExit?.(outcome.code);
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
