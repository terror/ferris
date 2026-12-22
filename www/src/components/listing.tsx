import { highlight } from '@/lib/syntax';

export function Listing({ code }: { code: string }) {
  return (
    <pre className='min-h-0 min-w-0 flex-1 overflow-auto py-3 font-mono text-sm/6'>
      {highlight(code).map((line, index) => (
        <div className='flex' key={index}>
          <span
            aria-hidden
            className='w-12 shrink-0 pr-1.5 text-right text-muted-foreground select-none'
          >
            {index + 1}
          </span>
          <code>
            {line.map(({ color, text }, index) => (
              <span key={index} style={{ color }}>
                {text}
              </span>
            ))}
          </code>
        </div>
      ))}
    </pre>
  );
}
