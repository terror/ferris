import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import type { ShareState } from '@/hooks/use-share';
import { useTheme } from '@/hooks/use-theme';
import type { Task } from '@/lib/bindings';
import { formatShortcut, runShortcut } from '@/lib/shortcuts';
import { setTheme } from '@/lib/theme';
import {
  AlignLeftIcon,
  BinaryIcon,
  BugIcon,
  CodeXmlIcon,
  ExpandIcon,
  FlaskConicalIcon,
  type LucideIcon,
  MoonIcon,
  PaperclipIcon,
  PlayIcon,
  RotateCcwIcon,
  SearchCodeIcon,
  Share2Icon,
  SquareIcon,
  SunIcon,
} from 'lucide-react';

const EMBED_LABELS: Record<ShareState, string> = {
  copied: 'HTML copied',
  expired: 'Couldn’t copy',
  failed: 'Couldn’t copy',
  idle: 'Embed',
  shared: 'Couldn’t copy',
};

const INSPECTIONS: { icon: LucideIcon; label: string; task: Task }[] = [
  { icon: ExpandIcon, label: 'Expand macros', task: 'expand' },
  { icon: BinaryIcon, label: 'Show assembly', task: 'assembly' },
  { icon: BugIcon, label: 'Run with Miri', task: 'miri' },
];

const SHARE_LABELS: Record<ShareState, string> = {
  copied: 'Link copied',
  expired: 'Run again to share',
  failed: 'Couldn’t share',
  idle: 'Share',
  shared: 'Link in address bar',
};

const TASKS: { icon: LucideIcon; label: string; task: Task; title: string }[] =
  [
    {
      icon: AlignLeftIcon,
      label: 'Format',
      task: 'format',
      title: `Format (${formatShortcut})`,
    },
    {
      icon: PaperclipIcon,
      label: 'Clippy',
      task: 'clippy',
      title: 'Check with Clippy',
    },
    {
      icon: FlaskConicalIcon,
      label: 'Test',
      task: 'test',
      title: 'Run tests',
    },
  ];

function Tool({
  disabled = false,
  icon: Icon,
  label,
  onClick,
  title,
}: {
  disabled?: boolean;
  icon: LucideIcon;
  label: string;
  onClick: () => void;
  title: string;
}) {
  return (
    <Button disabled={disabled} onClick={onClick} title={title} variant='ghost'>
      <Icon strokeWidth={1.75} />
      <span className='max-sm:sr-only'>{label}</span>
    </Button>
  );
}

export function Header({
  embedState,
  linkState,
  onEmbed,
  onReset,
  onShare,
  onStart,
  onStop,
  running,
}: {
  embedState: ShareState;
  linkState: ShareState;
  onEmbed: (() => void) | undefined;
  onReset: (() => void) | undefined;
  onShare: () => void;
  onStart: (task: Task) => void;
  onStop: () => void;
  running: boolean;
}) {
  const theme = useTheme();

  const next = theme === 'dark' ? 'light' : 'dark';

  const themeLabel = `Use ${next} theme`;

  const ThemeIcon = next === 'dark' ? MoonIcon : SunIcon;

  return (
    <header className='flex shrink-0 items-center gap-1 border-b px-3 py-2'>
      <h1 className='mr-auto text-sm font-semibold'>
        <a className='flex items-center gap-2' href='/'>
          <img alt='' className='size-5' src='/icon.svg' />
          <span className='max-sm:sr-only'>ferris</span>
        </a>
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
      {onEmbed && (
        <Tool
          icon={CodeXmlIcon}
          label={EMBED_LABELS[embedState]}
          onClick={onEmbed}
          title='Copy HTML to embed this snippet'
        />
      )}
      {onReset && (
        <Tool
          icon={RotateCcwIcon}
          label='Reset'
          onClick={onReset}
          title='Discard your changes to this snippet'
        />
      )}
      {TASKS.map(({ icon, label, task, title }) => (
        <Tool
          disabled={running}
          icon={icon}
          key={task}
          label={label}
          onClick={() => {
            onStart(task);
          }}
          title={title}
        />
      ))}
      <DropdownMenu>
        <DropdownMenuTrigger
          render={
            <Button
              disabled={running}
              title='Look closer at your program'
              variant='ghost'
            />
          }
        >
          <SearchCodeIcon strokeWidth={1.75} />
          <span className='max-sm:sr-only'>Inspect</span>
        </DropdownMenuTrigger>
        <DropdownMenuContent align='end' className='w-44'>
          {INSPECTIONS.map(({ icon: Icon, label, task }) => (
            <DropdownMenuItem
              className='pointer-coarse:min-h-11'
              key={task}
              onClick={() => {
                onStart(task);
              }}
            >
              <Icon strokeWidth={1.75} />
              {label}
            </DropdownMenuItem>
          ))}
        </DropdownMenuContent>
      </DropdownMenu>
      <Tool
        disabled={running}
        icon={Share2Icon}
        label={SHARE_LABELS[linkState]}
        onClick={onShare}
        title='Create a link to this code and its output'
      />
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
