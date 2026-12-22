import { DEFAULT_SPLIT, MAX_SPLIT, MIN_SPLIT } from '@/lib/split';
import { cn } from '@/lib/utils';
import { type KeyboardEvent, type PointerEvent, useRef } from 'react';

const STEP = 2;

export function ResizeHandle({
  onResize,
  split,
  wide,
}: {
  onResize: (split: number) => void;
  split: number;
  wide: boolean;
}) {
  const offset = useRef<number>(undefined);

  const position = ({
    clientX,
    clientY,
    currentTarget,
  }: PointerEvent<HTMLElement>): number => {
    const { height, left, top, width } =
      currentTarget.parentElement!.parentElement!.getBoundingClientRect();

    return (wide ? (clientX - left) / width : (clientY - top) / height) * 100;
  };

  const press = (event: KeyboardEvent) => {
    const next = {
      ArrowDown: split + STEP,
      ArrowLeft: split - STEP,
      ArrowRight: split + STEP,
      ArrowUp: split - STEP,
      End: MAX_SPLIT,
      Home: MIN_SPLIT,
    }[event.key];

    if (next !== undefined) {
      event.preventDefault();
      onResize(next);
    }
  };

  const release = () => {
    offset.current = undefined;
  };

  return (
    <div className='relative z-10'>
      <div
        aria-label='Resize output'
        aria-orientation={wide ? 'vertical' : 'horizontal'}
        aria-valuemax={MAX_SPLIT}
        aria-valuemin={MIN_SPLIT}
        aria-valuenow={split}
        className={cn(
          'absolute touch-none outline-none select-none after:absolute after:transition-colors hover:after:bg-input focus-visible:after:bg-ring active:after:bg-ring',
          wide
            ? 'inset-y-0 -left-1 w-2 cursor-col-resize after:inset-y-0 after:left-1 after:w-0.5 pointer-coarse:-left-2.5 pointer-coarse:w-5 pointer-coarse:after:left-2.5'
            : 'inset-x-0 -top-1 h-2 cursor-row-resize after:inset-x-0 after:top-1 after:h-0.5 pointer-coarse:-top-2.5 pointer-coarse:h-5 pointer-coarse:after:top-2.5'
        )}
        onDoubleClick={() => {
          onResize(DEFAULT_SPLIT);
        }}
        onKeyDown={press}
        onLostPointerCapture={release}
        onPointerDown={(event) => {
          if (event.button === 0) {
            event.currentTarget.setPointerCapture(event.pointerId);
            offset.current = split - position(event);
          }
        }}
        onPointerMove={(event) => {
          if (offset.current !== undefined) {
            onResize(position(event) + offset.current);
          }
        }}
        onPointerUp={release}
        role='separator'
        tabIndex={0}
        title='Drag to resize, double-click to reset'
      />
    </div>
  );
}
