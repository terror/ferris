import type { Navigation } from '@/lib/navigation';
import type { Runner } from '@/lib/runner';
import { lazy, Suspense, useSyncExternalStore } from 'react';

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
  navigation,
  runner,
}: {
  navigation: Navigation;
  runner: Runner;
}) {
  const { draft, embedded, id, original, status, version } =
    useSyncExternalStore(navigation.subscribe, navigation.getSnapshot);

  if (status !== 'ready') {
    return (
      <main className='flex h-dvh flex-col items-center justify-center gap-4 px-6 text-center text-sm'>
        <p>{MESSAGES[status]}</p>
        {status !== 'loading' && !embedded && (
          <a className='underline underline-offset-4' href='/'>
            Start a new one
          </a>
        )}
      </main>
    );
  }

  return (
    <Suspense>
      {embedded && id !== undefined && original !== undefined ? (
        <Embed id={id} key={version} original={original} runner={runner} />
      ) : (
        <Playground
          draft={draft}
          id={id}
          key={version}
          onOpen={navigation.open}
          onShare={navigation.share}
          original={original}
          runner={runner}
        />
      )}
    </Suspense>
  );
}
