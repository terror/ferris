import { AnsiParser, type Segment } from '@/lib/ansi';
import type { CompilerDiagnostic } from '@/lib/diagnostics';
import { Store } from '@/lib/store';

const SHAREABLE = new Set(['exit', 'output-limit', 'timeout']);

const STREAMS = ['stdout', 'stderr', 'diagnostic'] as const;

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

interface Output {
  data: string;
  stream: 'diagnostic' | 'stderr' | 'stdin' | 'stdout';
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
  running: false,
  segments: [],
  source: '',
  task: 'run',
};

export class Runner extends Store<Snapshot> {
  private execution: Execution | null = null;

  private output: Output[] = [];

  private parsers = { stderr: new AnsiParser(), stdout: new AnsiParser() };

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
    this.parsers = { stderr: new AnsiParser(), stdout: new AnsiParser() };

    this.update({ segments: [] });
  }

  readonly closeInput = (): void => {
    this.send({ kind: 'eof' });
  };

  readonly executionOf = (code: string): Execution | null =>
    this.snapshot.source === code ? this.execution : null;

  private finish(outcome: Outcome): void {
    const { socket } = this;

    const duration = performance.now() - this.started;

    const { compiled, task } = this.snapshot;

    this.socket = undefined;

    socket?.close();

    if (task !== 'format' && SHAREABLE.has(outcome.kind)) {
      const { output } = this;

      this.execution = { compiled, duration, outcome, output, task };
    }

    this.update({ duration, outcome, running: false });
  }

  readonly format = (
    code: string,
    onFormatted: (formatted: string) => void
  ): void => {
    let failed = false;

    let formatted = '';

    this.start('format', code, {
      onExit: (code) => {
        if (code === 0) {
          onFormatted(formatted);
        }
      },
      onOutput: (output) => {
        if (output.stream === 'stdout') {
          formatted += output.data;
          return;
        }

        if (!failed) {
          failed = true;
          this.clear();
        }

        this.show(output);
      },
    });
  };

  readonly input = (data: string): void => {
    if (this.send({ data, kind: 'stdin' })) {
      this.record({ data, stream: 'stdin' });
    }
  };

  private record(output: Output): void {
    const last = this.output.at(-1);

    if (last?.stream === output.stream && output.stream !== 'diagnostic') {
      last.data += output.data;
    } else {
      this.output.push({ ...output });
    }

    this.show(output);
  }

  readonly restore = (code: string, execution: Execution | null): void => {
    const { socket } = this;

    this.socket = undefined;

    socket?.close();

    this.clear();

    this.update({ ...IDLE, source: code });

    this.execution = execution;

    if (execution) {
      const { compiled, duration, outcome, output, task } = execution;

      for (const entry of output) {
        this.show(entry);
      }

      this.update({ compiled, duration, outcome, task });
    }
  };

  readonly run = (task: Exclude<Task, 'format'>, code: string): void => {
    this.execution = null;

    this.output = [];

    this.clear();

    this.update({ diagnostics: [], source: code });

    this.start(task, code, {
      onOutput: (output) => {
        this.record(output);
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

  private show({ data, stream }: Output): void {
    switch (stream) {
      case 'diagnostic': {
        const diagnostic = JSON.parse(data) as CompilerDiagnostic;

        this.update({
          diagnostics: [...this.snapshot.diagnostics, diagnostic],
        });

        this.append(this.parsers.stderr.parse(diagnostic.rendered ?? ''));

        break;
      }
      case 'stderr':
      case 'stdout':
        this.append(this.parsers[stream].parse(data));
        break;
      case 'stdin':
        this.append([{ style: { dim: true }, text: data }]);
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
      onOutput: (output: Output) => void;
    }
  ): void {
    this.socket?.close();

    const socket = new WebSocket(this.url);

    const decoders = STREAMS.map(() => new TextDecoder());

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

          const [index] = bytes;

          onOutput({
            data: decoders[index].decode(bytes.subarray(1), { stream: true }),
            stream: STREAMS[index],
          });

          return;
        }

        const message = JSON.parse(data) as Outcome | { kind: 'compiled' };

        if (message.kind === 'compiled') {
          this.update({ compiled: true });
          return;
        }

        this.finish(message);

        if (message.kind === 'exit') {
          onExit?.(message.code);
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
