import type { Execution } from '@/lib/runner';

export interface Snippet {
  code: string;
  execution: Execution | null;
}

export async function createSnippet(snippet: Snippet): Promise<string> {
  const response = await fetch('/api/snippets', {
    body: JSON.stringify(snippet),
    headers: { 'content-type': 'application/json' },
    method: 'POST',
  });

  if (!response.ok) {
    throw new Error(`failed to create snippet: ${response.status}`);
  }

  return response.text();
}

export async function loadSnippet(id: string): Promise<Snippet | undefined> {
  const response = await fetch(`/api/snippets/${id}`);

  if (response.status === 404) {
    return undefined;
  }

  if (!response.ok) {
    throw new Error(`failed to load snippet: ${response.status}`);
  }

  return (await response.json()) as Snippet;
}

export function parseSnippetId(pathname: string): string | undefined {
  return /^\/s\/([\dA-Za-z]+)\/?$/.exec(pathname)?.[1];
}

export function snippetPath(id: string): string {
  return `/s/${id}`;
}
