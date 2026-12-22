import type { Snippet, SnippetRequest } from '@/lib/bindings';

export class ExpiredError extends Error {}

export async function createSnippet(request: SnippetRequest): Promise<string> {
  const response = await fetch('/api/snippets', {
    body: JSON.stringify(request),
    headers: { 'content-type': 'application/json' },
    method: 'POST',
  });

  if (response.status === 404) {
    throw new ExpiredError('execution is no longer available');
  }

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

export function embedPath(id: string): string {
  return `/e/${id}`;
}

export function snippetPath(id: string): string {
  return `/s/${id}`;
}
