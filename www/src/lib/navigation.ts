import type { Execution, Runner } from '@/lib/runner';
import { loadSnippet, parseSnippetId, snippetPath } from '@/lib/snippet';
import { Store } from '@/lib/store';

interface Route {
  id: string | undefined;
  original: string | undefined;
  status: 'failed' | 'loading' | 'missing' | 'ready';
  version: number;
}

export class Navigation extends Store<Route> {
  constructor(private readonly runner: Runner) {
    super({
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

  private async load(id: string): Promise<void> {
    this.update({ id, original: undefined, status: 'loading' });

    try {
      const snippet = await loadSnippet(id);

      if (this.snapshot.id !== id) {
        return;
      }

      if (snippet) {
        this.show(id, snippet.code, snippet.execution);
      } else {
        this.update({ status: 'missing' });
      }
    } catch (error) {
      console.warn(error);

      if (this.snapshot.id === id) {
        this.update({ status: 'failed' });
      }
    }
  }

  private readonly restore = (): void => {
    const id = parseSnippetId(location.pathname);

    if (id === undefined) {
      this.show(undefined, undefined, null);
    } else {
      void this.load(id);
    }
  };

  readonly share = (id: string, original: string): void => {
    history.pushState(null, '', snippetPath(id));

    this.update({ id, original });
  };

  private show(
    id: string | undefined,
    original: string | undefined,
    execution: Execution | null
  ): void {
    this.runner.restore(original ?? '', execution);

    this.update({
      id,
      original,
      status: 'ready',
      version: this.snapshot.version + 1,
    });
  }
}
