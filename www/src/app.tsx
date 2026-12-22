import { Editor } from '@/components/editor';
import { Header } from '@/components/header';
import { Output } from '@/components/output';
import { loadDraft, saveDraft } from '@/lib/draft';
import type { Runner } from '@/lib/runner';
import { useState, useSyncExternalStore } from 'react';

export function App({ runner }: { runner: Runner }) {
  const { running } = useSyncExternalStore(
    runner.subscribe,
    runner.getSnapshot
  );

  const [code, setCode] = useState(loadDraft);

  const run = () => {
    runner.run(code);
  };

  return (
    <div className='flex h-dvh flex-col'>
      <Header onRun={run} onStop={runner.stop} running={running} />
      <main className='flex min-h-0 flex-1 flex-col md:flex-row'>
        <Editor
          code={code}
          onChange={(code) => {
            setCode(code);
            saveDraft(code);
          }}
          onRun={run}
        />
        <Output runner={runner} />
      </main>
    </div>
  );
}
