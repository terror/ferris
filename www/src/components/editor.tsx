import { loadDraft, saveDraft } from '@/lib/draft';
import { createEditor } from '@/lib/editor';
import { useEffect, useRef } from 'react';

export function Editor() {
  const parent = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const view = createEditor(parent.current!, loadDraft(), saveDraft);

    if (matchMedia('(pointer: fine)').matches) {
      view.focus();
    }

    return () => {
      view.destroy();
    };
  }, []);

  return <div className='h-full' ref={parent} />;
}
