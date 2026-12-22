import { Editor, type EditorHandle } from '@/components/editor';
import { Header } from '@/components/header';
import { Output } from '@/components/output';
import { loadDraft, saveDraft } from '@/lib/draft';
import type { Runner, Task } from '@/lib/runner';
import { useRef, useState, useSyncExternalStore } from 'react';

export function App({ runner }: { runner: Runner }) {
  const { diagnostics, running, source } = useSyncExternalStore(
    runner.subscribe,
    runner.getSnapshot
  );

  const [code, setCode] = useState(loadDraft);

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

  return (
    <div className='flex h-dvh flex-col'>
      <Header onStart={start} onStop={runner.stop} running={running} />
      <main className='flex min-h-0 flex-1 flex-col md:flex-row'>
        <Editor
          code={code}
          diagnostics={diagnostics}
          onChange={(code) => {
            setCode(code);
            saveDraft(code);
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
