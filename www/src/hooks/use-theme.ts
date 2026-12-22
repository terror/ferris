import { currentTheme, subscribeTheme } from '@/lib/theme';
import { useSyncExternalStore } from 'react';

export function useTheme() {
  return useSyncExternalStore(subscribeTheme, currentTheme);
}
