import type { EditorHandle } from '@/components/editor';
import { Listing } from '@/components/listing';
import { Output } from '@/components/output';
import { Button } from '@/components/ui/button';
import { useStore } from '@/hooks/use-store';
import { isActive } from '@/lib/run-state';
import type { Runner } from '@/lib/runner';
import { snippetPath } from '@/lib/snippet';
import { PlayIcon, RotateCcwIcon, SquareIcon } from 'lucide-react';
import { lazy, Suspense, useRef, useState } from 'react';

const Editor = lazy(async () => {
  const { Editor } = await import('@/components/editor');

  return { default: Editor };
});

export function Embed({
  id,
  original,
  runner,
}: {
  id: string;
  original: string;
  runner: Runner;
}) {
  const { diagnostics, source, state } = useStore(runner);

  const running = isActive(state);

  const [code, setCode] = useState(original);

  const [editing, setEditing] = useState(false);

  const editor = useRef<EditorHandle>(null);

  const edit = () => {
    setEditing(true);
  };

  const run = () => {
    edit();
    runner.run('run', code);
  };

  return (
    <div className='flex h-dvh flex-col'>
      <main className='flex min-h-0 flex-1 flex-col'>
        <div
          className='flex min-h-0 flex-1 flex-col'
          onFocus={edit}
          onPointerEnter={edit}
          tabIndex={editing ? undefined : 0}
        >
          {editing ? (
            <Suspense fallback={<Listing code={code} />}>
              <Editor
                autoFocus={false}
                code={code}
                diagnostics={diagnostics}
                onChange={setCode}
                onFormat={() => {
                  if (!running) {
                    runner.format(code, (formatted) => {
                      editor.current?.replace(code, formatted);
                    });
                  }
                }}
                onRun={run}
                ref={editor}
                source={source}
              />
            </Suspense>
          ) : (
            <Listing code={code} />
          )}
        </div>
        <Output className='border-t' runner={runner} />
      </main>
      <footer className='flex shrink-0 items-center gap-1 border-t px-3 py-2'>
        <a
          className='mr-auto text-sm underline-offset-4 hover:underline'
          href={snippetPath(id)}
          rel='noopener'
          target='_blank'
        >
          Open in Ferris
        </a>
        {code !== original && (
          <Button
            onClick={() => {
              editor.current?.replace(code, original);
            }}
            variant='ghost'
          >
            <RotateCcwIcon strokeWidth={1.75} />
            Reset
          </Button>
        )}
        {running ? (
          <Button onClick={runner.stop} variant='secondary'>
            <SquareIcon />
            Stop
          </Button>
        ) : (
          <Button onClick={run}>
            <PlayIcon />
            Run
          </Button>
        )}
      </footer>
    </div>
  );
}
