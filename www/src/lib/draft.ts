import { readStorage, removeStorage, writeStorage } from '@/lib/storage';

const DEFAULT = `fn main() {
    println!("Hello, world!");
}
`;

function storageKey(id: string | undefined): string {
  return id === undefined ? 'draft' : `draft-${id}`;
}

export function clearDraft(id: string): void {
  removeStorage(storageKey(id));
}

export function loadDraft(id?: string, original = DEFAULT): string {
  const draft = readStorage(storageKey(id));

  return typeof draft === 'string' ? draft : original;
}

export function saveDraft(id: string | undefined, draft: string): void {
  writeStorage(storageKey(id), draft);
}
