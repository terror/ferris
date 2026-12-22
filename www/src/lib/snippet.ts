import type { Execution } from '@/lib/runner';

export interface Snippet {
  code: string;
  execution: Execution | null;
}

export class ExpiredError extends Error {}

export async function createSnippet(
  code: string,
  execution: string | null
): Promise<string> {
  const response = await fetch('/api/snippets', {
    body: JSON.stringify({ code, execution }),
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
