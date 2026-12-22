import { Playground } from '@/components/playground';
import type { Navigation } from '@/lib/navigation';
import type { Runner } from '@/lib/runner';
import { useSyncExternalStore } from 'react';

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
  const { id, original, status, version } = useSyncExternalStore(
    navigation.subscribe,
    navigation.getSnapshot
  );

  if (status !== 'ready') {
    return (
      <main className='flex h-dvh flex-col items-center justify-center gap-4 px-6 text-center text-sm'>
        <p>{MESSAGES[status]}</p>
        {status !== 'loading' && (
          <a className='underline underline-offset-4' href='/'>
            Start a new one
          </a>
        )}
      </main>
    );
  }

  return (
    <Playground
      id={id}
      key={version}
      onShare={navigation.share}
      original={original}
      runner={runner}
    />
  );
}
