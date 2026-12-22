import { Editor, type EditorHandle } from '@/components/editor';
import { Header } from '@/components/header';
import { Output } from '@/components/output';
import { Panes } from '@/components/panes';
import { useShare } from '@/hooks/use-share';
import { useStore } from '@/hooks/use-store';
import type { Task } from '@/lib/bindings';
import type { Checker } from '@/lib/checker';
import { clearDraft, loadDraft, saveDraft } from '@/lib/draft';
import { isActive } from '@/lib/run-state';
import type { Runner } from '@/lib/runner';
import { createSnippet, embedPath, snippetPath } from '@/lib/snippet';
import { parseLink } from '@/lib/target';
import { useEffect, useRef, useState } from 'react';

export function Playground({
  checker,
  draft,
  id,
  onOpen,
  onShare,
  original,
  runner,
}: {
  checker: Checker;
  draft: string | undefined;
  id: string | undefined;
  onOpen: (path: string) => void;
  onShare: (id: string, original: string) => void;
  original: string | undefined;
  runner: Runner;
}) {
  const { diagnostics, source, state } = useStore(runner);

  const { checked } = useStore(checker);

  const running = isActive(state);

  const [code, setCode] = useState(() => loadDraft(draft, original));

  const [shared, setShared] = useState<string | null>(null);

  const embed = useShare();

  const link = useShare();

  const editor = useRef<EditorHandle>(null);

  useEffect(() => checker.stop, [checker]);

  const start = (task: Task) => {
    if (task === 'format') {
      runner.format(code, (formatted) => {
        editor.current?.replace(code, formatted);
      });
    } else {
      checker.skip();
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

    const created = await createSnippet({ code, execution });

    if (draft !== undefined) {
      clearDraft(draft);
    }

    setShared(execution);

    onShare(created, code);

    return new URL(snippetPath(created), location.origin).href;
  };

  return (
    <div className='flex h-dvh flex-col'>
      <Header
        embedState={embed.state}
        linkState={link.state}
        onEmbed={
          id !== undefined && original === code
            ? () => {
                const { href } = new URL(embedPath(id), location.origin);

                void embed.share(
                  Promise.resolve(
                    `<iframe loading="lazy" src="${href}" style="border: 0; height: 480px; width: 100%" title="Ferris"></iframe>`
                  )
                );
              }
            : undefined
        }
        onReset={
          original !== undefined && original !== code
            ? () => {
                editor.current?.replace(code, original);
              }
            : undefined
        }
        onShare={() => {
          void link.share(create());
        }}
        onStart={start}
        onStop={runner.stop}
        running={running}
      />
      <Panes
        first={
          <Editor
            checked={checked}
            code={code}
            diagnostics={diagnostics}
            onChange={(code) => {
              const path = parseLink(code);

              if (path !== undefined) {
                onOpen(path);
                return;
              }

              setCode(code);

              checker.edit(code);

              if (draft !== undefined && code === original) {
                clearDraft(draft);
              } else {
                saveDraft(draft, code);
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
        }
        second={
          <Output
            className='border-t md:border-t-0 md:border-l'
            runner={runner}
          />
        }
      />
    </div>
  );
}
