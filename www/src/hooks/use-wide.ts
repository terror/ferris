import { useSyncExternalStore } from 'react';

const query = matchMedia('(min-width: 48rem)');

function isWide(): boolean {
  return query.matches;
}

function subscribe(listener: () => void): () => void {
  query.addEventListener('change', listener);

  return () => {
    query.removeEventListener('change', listener);
  };
}

export function useWide(): boolean {
  return useSyncExternalStore(subscribe, isWide);
}
