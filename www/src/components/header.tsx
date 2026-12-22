import { Button } from '@/components/ui/button';
import { useTheme } from '@/hooks/use-theme';
import type { Task } from '@/lib/runner';
import { formatShortcut, runShortcut } from '@/lib/shortcuts';
import { setTheme } from '@/lib/theme';
import { MoonIcon, PlayIcon, SquareIcon, SunIcon } from 'lucide-react';

const TASKS: { label: string; task: Task; title: string }[] = [
  { label: 'Format', task: 'format', title: `Format (${formatShortcut})` },
  { label: 'Clippy', task: 'clippy', title: 'Check with Clippy' },
  { label: 'Test', task: 'test', title: 'Run tests' },
];

export function Header({
  onStart,
  onStop,
  running,
}: {
  onStart: (task: Task) => void;
  onStop: () => void;
  running: boolean;
}) {
  const theme = useTheme();

  const next = theme === 'dark' ? 'light' : 'dark';

  const themeLabel = `Use ${next} theme`;

  const ThemeIcon = next === 'dark' ? MoonIcon : SunIcon;

  return (
    <header className='flex shrink-0 items-center gap-1 border-b px-3 py-2 sm:gap-2'>
      <h1 className='mr-auto flex items-center gap-2 text-sm font-semibold'>
        <img alt='' className='size-5' src='/icon.svg' />
        <span className='max-sm:sr-only'>ferris</span>
      </h1>
      <Button
        aria-label={themeLabel}
        onClick={() => {
          setTheme(next);
        }}
        size='icon'
        title={themeLabel}
        variant='ghost'
      >
        <ThemeIcon strokeWidth={1.75} />
      </Button>
      {TASKS.map(({ label, task, title }) => (
        <Button
          disabled={running}
          key={task}
          onClick={() => {
            onStart(task);
          }}
          title={title}
          variant='ghost'
        >
          {label}
        </Button>
      ))}
      {running ? (
        <Button onClick={onStop} variant='secondary'>
          <SquareIcon />
          Stop
        </Button>
      ) : (
        <Button
          onClick={() => {
            onStart('run');
          }}
          title={`Run (${runShortcut})`}
        >
          <PlayIcon />
          Run
        </Button>
      )}
    </header>
  );
}
