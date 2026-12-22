import type { Runner } from '@/lib/runner';
import {
  loadSnippet,
  parseSnippetId,
  type Snippet,
  snippetPath,
} from '@/lib/snippet';
import { Store } from '@/lib/store';

interface Route {
  id: string | undefined;
  snippet: Snippet | undefined;
  status: 'failed' | 'loading' | 'missing' | 'ready';
  version: number;
}

export class Navigation extends Store<Route> {
  constructor(private readonly runner: Runner) {
    super({ id: undefined, snippet: undefined, status: 'loading', version: 0 });

    window.addEventListener('popstate', this.restore);

    this.restore();
  }

  destroy(): void {
    window.removeEventListener('popstate', this.restore);
  }

  private async load(id: string): Promise<void> {
    this.update({ id, snippet: undefined, status: 'loading' });

    try {
      const snippet = await loadSnippet(id);

      if (this.snapshot.id === id) {
        this.show(id, snippet, snippet ? 'ready' : 'missing');
      }
    } catch (error) {
      console.warn(error);

      if (this.snapshot.id === id) {
        this.show(id, undefined, 'failed');
      }
    }
  }

  private readonly restore = (): void => {
    const id = parseSnippetId(location.pathname);

    if (id === undefined) {
      this.show(undefined, undefined, 'ready');
    } else {
      void this.load(id);
    }
  };

  readonly share = (id: string, snippet: Snippet): void => {
    history.pushState(null, '', snippetPath(id));

    this.update({ id, snippet });
  };

  private show(
    id: string | undefined,
    snippet: Snippet | undefined,
    status: Route['status']
  ): void {
    this.runner.restore(snippet?.code ?? '', snippet?.execution ?? null);

    this.update({ id, snippet, status, version: this.snapshot.version + 1 });
  }
}
