import { type CompilerDiagnostic, showDiagnostics } from '@/lib/diagnostics';
import { createEditor, replaceCode } from '@/lib/editor';
import type { EditorView } from '@codemirror/view';
import {
  type Ref,
  useEffect,
  useEffectEvent,
  useImperativeHandle,
  useRef,
} from 'react';

export interface EditorHandle {
  replace: (code: string, replacement: string) => void;
}

export function Editor({
  code,
  diagnostics,
  onChange,
  onFormat,
  onRun,
  ref,
  source,
}: {
  code: string;
  diagnostics: CompilerDiagnostic[];
  onChange: (code: string) => void;
  onFormat: () => void;
  onRun: () => void;
  ref: Ref<EditorHandle>;
  source: string;
}) {
  const parent = useRef<HTMLDivElement>(null);

  const view = useRef<EditorView>(null);

  const change = useEffectEvent(onChange);

  const format = useEffectEvent(onFormat);

  const run = useEffectEvent(onRun);

  const create = useEffectEvent((parent: HTMLElement) =>
    createEditor(parent, code, {
      onChange: change,
      onFormat: format,
      onRun: run,
    })
  );

  useEffect(() => {
    const current = create(parent.current!);

    view.current = current;

    if (matchMedia('(pointer: fine)').matches) {
      current.focus();
    }

    return () => {
      view.current = null;
      current.destroy();
    };
  }, []);

  useEffect(() => {
    if (view.current) {
      showDiagnostics(view.current, source, diagnostics);
    }
  }, [diagnostics, source]);

  useImperativeHandle(
    ref,
    () => ({
      replace(code, replacement) {
        if (view.current) {
          replaceCode(view.current, code, replacement);
        }
      },
    }),
    []
  );

  return <div className='min-h-0 min-w-0 flex-1' ref={parent} />;
}
