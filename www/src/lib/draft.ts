import { readStorage, writeStorage } from '@/lib/storage';

const DEFAULT = `fn main() {
    println!("Hello, world!");
}
`;

const STORAGE_KEY = 'draft';

export function loadDraft(): string {
  const draft = readStorage(STORAGE_KEY);

  return typeof draft === 'string' ? draft : DEFAULT;
}

export function saveDraft(draft: string): void {
  writeStorage(STORAGE_KEY, draft);
}
