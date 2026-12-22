import { Editor, type EditorHandle } from '@/components/editor';
import { Header } from '@/components/header';
import { Output } from '@/components/output';
import { useShare } from '@/hooks/use-share';
import { clearDraft, loadDraft, saveDraft } from '@/lib/draft';
import type { Runner, Task } from '@/lib/runner';
import { createSnippet, type Snippet, snippetPath } from '@/lib/snippet';
import { useRef, useState, useSyncExternalStore } from 'react';

export function Playground({
  id,
  onShare,
  runner,
  snippet,
}: {
  id: string | undefined;
  onShare: (id: string, snippet: Snippet) => void;
  runner: Runner;
  snippet: Snippet | undefined;
}) {
  const { diagnostics, running, source } = useSyncExternalStore(
    runner.subscribe,
    runner.getSnapshot
  );

  const [code, setCode] = useState(() => loadDraft(id, snippet?.code));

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
      snippet?.code === code &&
      snippet.execution === execution
    ) {
      return location.href;
    }

    const created = { code, execution };

    const createdId = await createSnippet(created);

    if (id !== undefined) {
      clearDraft(id);
    }

    onShare(createdId, created);

    return new URL(snippetPath(createdId), location.origin).href;
  };

  return (
    <div className='flex h-dvh flex-col'>
      <Header
        onReset={
          snippet && snippet.code !== code
            ? () => {
                editor.current?.replace(code, snippet.code);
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

            if (id !== undefined && code === snippet?.code) {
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
