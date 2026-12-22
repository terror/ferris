import { ResizeHandle } from '@/components/resize-handle';
import { useWide } from '@/hooks/use-wide';
import { parseSplit } from '@/lib/split';
import { readStorage, writeStorage } from '@/lib/storage';
import { type ReactNode, useState } from 'react';

const STORAGE_KEY = 'split';

export function Panes({
  first,
  second,
}: {
  first: ReactNode;
  second: ReactNode;
}) {
  const [split, setSplit] = useState(() =>
    parseSplit(readStorage(STORAGE_KEY))
  );

  const wide = useWide();

  const resize = (value: number) => {
    const split = parseSplit(value);

    setSplit(split);
    writeStorage(STORAGE_KEY, split);
  };

  return (
    <main className='flex min-h-0 flex-1 flex-col md:flex-row'>
      <div
        className='flex min-h-0 min-w-0 shrink-0'
        style={{ flexBasis: `${split}%` }}
      >
        {first}
      </div>
      <ResizeHandle onResize={resize} split={split} wide={wide} />
      {second}
    </main>
  );
}
