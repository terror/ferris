import { ExpiredError } from '@/lib/snippet';
import { useEffect, useState } from 'react';

export type ShareState = 'copied' | 'expired' | 'failed' | 'idle' | 'shared';

async function copy(link: Promise<string>): Promise<boolean> {
  const blob = link.then((link) => new Blob([link], { type: 'text/plain' }));

  try {
    await Promise.all([blob, write(blob)]);

    return true;
  } catch {
    return false;
  }
}

async function write(blob: Promise<Blob>): Promise<void> {
  await navigator.clipboard.write([new ClipboardItem({ 'text/plain': blob })]);
}

export function useShare() {
  const [state, setState] = useState<ShareState>('idle');

  useEffect(() => {
    if (state === 'idle') {
      return undefined;
    }

    const timeout = setTimeout(() => {
      setState('idle');
    }, 2000);

    return () => {
      clearTimeout(timeout);
    };
  }, [state]);

  const share = async (link: Promise<string>) => {
    const copied = copy(link);

    try {
      await link;

      setState((await copied) ? 'copied' : 'shared');
    } catch (error) {
      console.warn(error);
      setState(error instanceof ExpiredError ? 'expired' : 'failed');
    }
  };

  return { share, state };
}
