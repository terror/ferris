import { Button } from '@/components/ui/button';
import type { Style } from '@/lib/ansi';
import type { Runner } from '@/lib/runner';
import { describe } from '@/lib/status';
import { cn } from '@/lib/utils';
import { useState, useSyncExternalStore } from 'react';

function segmentClassName({ bold, dim, italic, underline }: Style): string {
  return cn(
    bold && 'font-semibold',
    dim && 'opacity-70',
    italic && 'italic',
    underline && 'underline'
  );
}

export function Output({
  className,
  runner,
}: {
  className: string;
  runner: Runner;
}) {
  const snapshot = useSyncExternalStore(runner.subscribe, runner.getSnapshot);

  const { pending, running, segments, task } = snapshot;

  const interactive =
    running && !pending && ['miri', 'run', 'test'].includes(task);

  const [line, setLine] = useState('');

  return (
    <section
      aria-label='Output'
      className={cn('flex min-h-0 min-w-0 flex-1 flex-col', className)}
    >
      <div className='flex min-h-0 flex-1 flex-col-reverse overflow-auto'>
        <pre className='mb-auto p-3 font-mono text-sm/6 wrap-break-word whitespace-pre-wrap'>
          {segments.map(({ style, text }, index) => (
            <span
              className={segmentClassName(style)}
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
        {describe(snapshot)}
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
          disabled={!interactive}
          onChange={(event) => {
            setLine(event.target.value);
          }}
          placeholder='Standard input'
          spellCheck={false}
          value={line}
        />
        <Button
          disabled={!interactive}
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
