import type { Runner } from '@/lib/runner';
import { type Snippet, snippetPath } from '@/lib/snippet';
import { Store } from '@/lib/store';
import { draftKey, loadTarget, parseTarget } from '@/lib/target';

interface Route {
  draft: string | undefined;
  embedded: boolean;
  id: string | undefined;
  original: string | undefined;
  status: 'failed' | 'loading' | 'missing' | 'ready';
  version: number;
}

export class Navigation extends Store<Route> {
  constructor(private readonly runner: Runner) {
    super({
      draft: undefined,
      embedded: false,
      id: undefined,
      original: undefined,
      status: 'loading',
      version: 0,
    });

    window.addEventListener('popstate', this.restore);

    this.restore();
  }

  destroy(): void {
    window.removeEventListener('popstate', this.restore);
  }

  private async load(snippet: Promise<Snippet | undefined>): Promise<void> {
    const { version } = this.snapshot;

    try {
      const loaded = await snippet;

      if (this.snapshot.version !== version) {
        return;
      }

      if (loaded) {
        this.show(loaded);
      } else {
        this.update({ status: 'missing' });
      }
    } catch (error) {
      console.warn(error);

      if (this.snapshot.version === version) {
        this.update({ status: 'failed' });
      }
    }
  }

  readonly open = (path: string): void => {
    history.pushState(null, '', path);

    this.restore();
  };

  private readonly restore = (): void => {
    const target = parseTarget(location);

    this.update({
      draft: draftKey(target),
      embedded: target.kind === 'snippet' && target.embedded,
      id: target.kind === 'snippet' ? target.id : undefined,
      original: undefined,
      status: 'loading',
      version: this.snapshot.version + 1,
    });

    if (target.kind === 'draft') {
      this.show(undefined);
    } else {
      void this.load(loadTarget(target));
    }
  };

  readonly share = (id: string, original: string): void => {
    history.pushState(null, '', snippetPath(id));

    this.update({ draft: id, id, original });
  };

  private show(snippet: Snippet | undefined): void {
    this.runner.restore(snippet?.code ?? '', snippet?.execution ?? null);

    this.update({ original: snippet?.code, status: 'ready' });
  }
}
