import { Button } from '@/components/ui/button';
import { useTheme } from '@/hooks/use-theme';
import { setTheme } from '@/lib/theme';
import { MoonIcon, SunIcon } from 'lucide-react';

export function Header() {
  const theme = useTheme();

  const next = theme === 'dark' ? 'light' : 'dark';

  const label = `Use ${next} theme`;

  const Icon = next === 'dark' ? MoonIcon : SunIcon;

  return (
    <header className='flex shrink-0 items-center justify-between border-b px-3 py-2'>
      <h1 className='flex items-center gap-2 text-sm font-semibold'>
        <img alt='' className='size-5' src='/icon.svg' />
        ferris
      </h1>
      <Button
        aria-label={label}
        onClick={() => {
          setTheme(next);
        }}
        size='icon'
        title={label}
        variant='ghost'
      >
        <Icon strokeWidth={1.75} />
      </Button>
    </header>
  );
}
