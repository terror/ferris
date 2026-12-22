import { Editor, type EditorHandle } from '@/components/editor';
import { Header } from '@/components/header';
import { Output } from '@/components/output';
import { useShare } from '@/hooks/use-share';
import { clearDraft, loadDraft, saveDraft } from '@/lib/draft';
import type { Runner, Task } from '@/lib/runner';
import { createSnippet, snippetPath } from '@/lib/snippet';
import { useRef, useState, useSyncExternalStore } from 'react';

export function Playground({
  id,
  onShare,
  original,
  runner,
}: {
  id: string | undefined;
  onShare: (id: string, original: string) => void;
  original: string | undefined;
  runner: Runner;
}) {
  const { diagnostics, running, source } = useSyncExternalStore(
    runner.subscribe,
    runner.getSnapshot
  );

  const [code, setCode] = useState(() => loadDraft(id, original));

  const [shared, setShared] = useState<string | null>(null);

  const { share, state } = useShare();

  const editor = useRef<EditorHandle>(null);

  const start = (task: Task) => {
    if (task === 'format') {
      runner.format(code, (formatted) => {
        editor.current?.replace(code, formatted);
      });
    } else {
      runner.run(task, code);
    }
  };

  const create = async (): Promise<string> => {
    const execution = runner.executionOf(code);

    if (
      id !== undefined &&
      original === code &&
      (execution === null || execution === shared)
    ) {
      return location.href;
    }

    const created = await createSnippet(code, execution);

    if (id !== undefined) {
      clearDraft(id);
    }

    setShared(execution);

    onShare(created, code);

    return new URL(snippetPath(created), location.origin).href;
  };

  return (
    <div className='flex h-dvh flex-col'>
      <Header
        onReset={
          original !== undefined && original !== code
            ? () => {
                editor.current?.replace(code, original);
              }
            : undefined
        }
        onShare={() => {
          void share(create());
        }}
        onStart={start}
        onStop={runner.stop}
        running={running}
        shareState={state}
      />
      <main className='flex min-h-0 flex-1 flex-col md:flex-row'>
        <Editor
          code={code}
          diagnostics={diagnostics}
          onChange={(code) => {
            setCode(code);

            if (id !== undefined && code === original) {
              clearDraft(id);
            } else {
              saveDraft(id, code);
            }
          }}
          onFormat={() => {
            if (!running) {
              start('format');
            }
          }}
          onRun={() => {
            start('run');
          }}
          ref={editor}
          source={source}
        />
        <Output runner={runner} />
      </main>
    </div>
  );
}
