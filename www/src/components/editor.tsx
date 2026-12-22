import { createEditor } from '@/lib/editor';
import { useEffect, useEffectEvent, useRef } from 'react';

export function Editor({
  code,
  onChange,
  onRun,
}: {
  code: string;
  onChange: (code: string) => void;
  onRun: () => void;
}) {
  const parent = useRef<HTMLDivElement>(null);

  const change = useEffectEvent(onChange);

  const run = useEffectEvent(onRun);

  const create = useEffectEvent((parent: HTMLElement) =>
    createEditor(parent, code, { onChange: change, onRun: run })
  );

  useEffect(() => {
    const view = create(parent.current!);

    if (matchMedia('(pointer: fine)').matches) {
      view.focus();
    }

    return () => {
      view.destroy();
    };
  }, []);

  return <div className='min-h-0 min-w-0 flex-1' ref={parent} />;
}
