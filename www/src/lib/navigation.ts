import type { Snippet } from '@/lib/bindings';
import type { Runner } from '@/lib/runner';
import { snippetPath } from '@/lib/snippet';
import { Store } from '@/lib/store';
import {
  draftKey,
  loadTarget,
  parseTarget,
  type RemoteTarget,
} from '@/lib/target';

type Page =
  | {
      draft: string | undefined;
      id: string | undefined;
      kind: 'playground';
      original: string | undefined;
    }
  | { embedded: boolean; kind: 'failed' | 'loading' | 'missing' }
  | { id: string; kind: 'embed'; original: string };

interface Route {
  page: Page;
  version: number;
}

function isEmbedded(target: RemoteTarget): boolean {
  return target.kind === 'snippet' && target.embedded;
}

function snippetPage(target: RemoteTarget, original: string): Page {
  if (target.kind !== 'snippet') {
    return {
      draft: draftKey(target),
      id: undefined,
      kind: 'playground',
      original,
    };
  }

  const { embedded, id } = target;

  return embedded
    ? { id, kind: 'embed', original }
    : { draft: draftKey(target), id, kind: 'playground', original };
}

export class Navigation extends Store<Route> {
  constructor(private readonly runner: Runner) {
    super({ page: { embedded: false, kind: 'loading' }, version: 0 });

    window.addEventListener('popstate', this.restore);

    this.restore();
  }

  destroy(): void {
    window.removeEventListener('popstate', this.restore);
  }

  private async load(target: RemoteTarget): Promise<void> {
    const { version } = this.snapshot;

    const resolution = await this.resolve(target);

    if (this.snapshot.version !== version) {
      return;
    }

    if (resolution.kind === 'loaded') {
      const { code, execution } = resolution.snippet;

      this.runner.restore(code, execution);

      this.update({ page: snippetPage(target, code) });
    } else {
      this.update({
        page: { embedded: isEmbedded(target), kind: resolution.kind },
      });
    }
  }

  readonly open = (path: string): void => {
    history.pushState(null, '', path);

    this.restore();
  };

  private async resolve(
    target: RemoteTarget
  ): Promise<
    { kind: 'failed' | 'missing' } | { kind: 'loaded'; snippet: Snippet }
  > {
    try {
      const snippet = await loadTarget(target);

      return snippet ? { kind: 'loaded', snippet } : { kind: 'missing' };
    } catch (error) {
      console.warn(error);

      return { kind: 'failed' };
    }
  }

  private readonly restore = (): void => {
    const target = parseTarget(location);

    const version = this.snapshot.version + 1;

    if (target.kind === 'draft') {
      this.runner.restore('', null);

      this.update({
        page: {
          draft: undefined,
          id: undefined,
          kind: 'playground',
          original: undefined,
        },
        version,
      });
    } else {
      this.update({
        page: { embedded: isEmbedded(target), kind: 'loading' },
        version,
      });

      void this.load(target);
    }
  };

  readonly share = (id: string, original: string): void => {
    history.pushState(null, '', snippetPath(id));

    this.update({ page: { draft: id, id, kind: 'playground', original } });
  };
}
