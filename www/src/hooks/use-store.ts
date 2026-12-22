import type { Store } from '@/lib/store';
import { useSyncExternalStore } from 'react';

export function useStore<T extends object>(store: Store<T>): T {
  return useSyncExternalStore(store.subscribe, store.getSnapshot);
}
