import { useStore } from '@/hooks/use-store';
import type { Checker } from '@/lib/checker';
import type { Navigation } from '@/lib/navigation';
import type { Runner } from '@/lib/runner';
import { lazy, Suspense } from 'react';

const Embed = lazy(async () => {
  const { Embed } = await import('@/components/embed');

  return { default: Embed };
});

const Playground = lazy(async () => {
  const { Playground } = await import('@/components/playground');

  return { default: Playground };
});

const MESSAGES = {
  failed: 'Couldn’t load this snippet. Check your connection and try again.',
  loading: 'Loading…',
  missing: 'This snippet doesn’t exist.',
};

export function App({
  checker,
  navigation,
  runner,
}: {
  checker: Checker;
  navigation: Navigation;
  runner: Runner;
}) {
  const { page, version } = useStore(navigation);

  switch (page.kind) {
    case 'embed':
      return (
        <Suspense>
          <Embed
            id={page.id}
            key={version}
            original={page.original}
            runner={runner}
          />
        </Suspense>
      );
    case 'failed':
    case 'loading':
    case 'missing':
      return (
        <main className='flex h-dvh flex-col items-center justify-center gap-4 px-6 text-center text-sm'>
          <p>{MESSAGES[page.kind]}</p>
          {page.kind !== 'loading' && !page.embedded && (
            <a className='underline underline-offset-4' href='/'>
              Start a new one
            </a>
          )}
        </main>
      );
    case 'playground':
      return (
        <Suspense>
          <Playground
            checker={checker}
            draft={page.draft}
            id={page.id}
            key={version}
            onOpen={navigation.open}
            onShare={navigation.share}
            original={page.original}
            runner={runner}
          />
        </Suspense>
      );
  }
}
