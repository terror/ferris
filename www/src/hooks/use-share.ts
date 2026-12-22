import { useEffect, useState } from 'react';

export type ShareState = 'copied' | 'failed' | 'idle' | 'shared';

async function copy(link: Promise<string>): Promise<boolean> {
  try {
    await navigator.clipboard.write([
      new ClipboardItem({
        'text/plain': link.then(
          (link) => new Blob([link], { type: 'text/plain' })
        ),
      }),
    ]);

    return true;
  } catch {
    return false;
  }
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
      setState('failed');
    }
  };

  return { share, state };
}
