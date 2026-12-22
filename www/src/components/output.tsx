import { Button } from '@/components/ui/button';
import type { Style } from '@/lib/ansi';
import type { Outcome, Runner } from '@/lib/runner';
import { runShortcut } from '@/lib/shortcuts';
import { cn } from '@/lib/utils';
import { useState, useSyncExternalStore } from 'react';

const DESCRIPTIONS = {
  busy: 'The server is busy, try again in a moment',
  disconnected: 'Lost connection to the server',
  error: 'The sandbox is unavailable',
  'output-limit': 'Stopped after too much output',
  stopped: 'Stopped',
  timeout: 'Timed out',
};

const SIGKILL = 137;

function describe(outcome: Outcome): string {
  if (outcome.kind !== 'exit') {
    return DESCRIPTIONS[outcome.kind];
  }

  if (outcome.code === SIGKILL) {
    return 'Killed, probably out of memory';
  }

  return outcome.code === 0 ? 'Finished' : `Exited with code ${outcome.code}`;
}

function className({ bold, dim, italic, underline }: Style): string {
  return cn(
    bold && 'font-semibold',
    dim && 'opacity-70',
    italic && 'italic',
    underline && 'underline'
  );
}

export function Output({ runner }: { runner: Runner }) {
  const { duration, outcome, running, segments } = useSyncExternalStore(
    runner.subscribe,
    runner.getSnapshot
  );

  const [line, setLine] = useState('');

  const status = outcome
    ? `${describe(outcome)} · ${(duration / 1000).toFixed(2)} s`
    : running
      ? 'Running…'
      : `Press ${runShortcut} to run`;

  return (
    <section
      aria-label='Output'
      className='flex min-h-0 min-w-0 flex-1 flex-col border-t md:border-t-0 md:border-l'
    >
      <div className='flex min-h-0 flex-1 flex-col-reverse overflow-auto'>
        <pre className='mb-auto p-3 font-mono text-sm/6 wrap-break-word whitespace-pre-wrap'>
          {segments.map(({ style, text }, index) => (
            <span
              className={className(style)}
              key={index}
              style={{
                backgroundColor: style.background,
                color: style.foreground,
              }}
            >
              {text}
            </span>
          ))}
        </pre>
      </div>
      <output className='border-t px-3 py-1.5 text-xs text-muted-foreground'>
        {status}
      </output>
      <form
        className='flex items-center gap-2 border-t px-3 py-1.5'
        onSubmit={(event) => {
          event.preventDefault();
          runner.input(`${line}\n`);
          setLine('');
        }}
      >
        <input
          aria-label='Standard input'
          autoCapitalize='off'
          autoComplete='off'
          className='min-w-0 flex-1 bg-transparent font-mono text-sm outline-none placeholder:text-muted-foreground disabled:opacity-50'
          disabled={!running}
          onChange={(event) => {
            setLine(event.target.value);
          }}
          placeholder='Standard input'
          spellCheck={false}
          value={line}
        />
        <Button
          disabled={!running}
          onClick={runner.closeInput}
          size='sm'
          title='Close standard input'
          type='button'
          variant='ghost'
        >
          End input
        </Button>
      </form>
    </section>
  );
}
