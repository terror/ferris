import type { Snippet } from '@/lib/bindings';
import { loadSnippet } from '@/lib/snippet';

type Target =
  | { code: string; kind: 'code' }
  | { embedded: boolean; id: string; kind: 'snippet' }
  | { id: string; kind: 'gist' }
  | { kind: 'draft' };

export type RemoteTarget = Exclude<Target, { kind: 'draft' }>;

interface Gist {
  files: Record<
    string,
    { content: string; language: string | null; truncated: boolean }
  >;
}

export function draftKey(target: RemoteTarget): string {
  switch (target.kind) {
    case 'code':
      return `code-${target.code}`;
    case 'gist':
      return `gist-${target.id}`;
    case 'snippet':
      return target.id;
  }
}

async function loadGist(id: string): Promise<Snippet | undefined> {
  const response = await fetch(`https://api.github.com/gists/${id}`);

  if (response.status === 404) {
    return undefined;
  }

  if (!response.ok) {
    throw new Error(`failed to load gist: ${response.status}`);
  }

  const files = Object.values(((await response.json()) as Gist).files);

  const file = files.find(({ language }) => language === 'Rust') ?? files.at(0);

  if (file?.truncated) {
    throw new Error('gist is too large');
  }

  return file && { code: file.content, execution: null };
}

export async function loadTarget(
  target: RemoteTarget
): Promise<Snippet | undefined> {
  switch (target.kind) {
    case 'code':
      return { code: target.code, execution: null };
    case 'gist':
      return loadGist(target.id);
    case 'snippet':
      return loadSnippet(target.id);
  }
}

export function parseLink(text: string): string | undefined {
  const link = text.trim();

  if (/\s/.test(link) || !URL.canParse(link)) {
    return undefined;
  }

  const url = new URL(link);

  if (url.hostname === 'gist.github.com') {
    const id = /^\/(?:[^/]+\/)?([\da-f]{20,})(?:\/|$)/.exec(url.pathname)?.[1];

    return id && `/?gist=${id}`;
  }

  if (url.hostname !== 'play.rust-lang.org') {
    return undefined;
  }

  const target = parseTarget(url);

  if (target.kind === 'code') {
    return `/?${new URLSearchParams({ code: target.code }).toString()}`;
  }

  return target.kind === 'gist' ? `/?gist=${target.id}` : undefined;
}

export function parseTarget({
  pathname,
  search,
}: {
  pathname: string;
  search: string;
}): Target {
  const snippet = /^\/([es])\/([\dA-Za-z]+)\/?$/.exec(pathname);

  if (snippet) {
    return { embedded: snippet[1] === 'e', id: snippet[2], kind: 'snippet' };
  }

  const parameters = new URLSearchParams(search);

  const code = parameters.get('code');

  if (code !== null) {
    return { code, kind: 'code' };
  }

  const id = parameters.get('gist');

  if (id !== null && /^[\da-f]+$/i.test(id)) {
    return { id, kind: 'gist' };
  }

  return { kind: 'draft' };
}
