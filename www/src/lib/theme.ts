const STORAGE_KEY = 'theme';

const listeners = new Set<() => void>();

const query = matchMedia('(prefers-color-scheme: dark)');

export type Theme = 'dark' | 'light';

export function currentTheme(): Theme {
  const { theme } = document.documentElement.dataset;

  if (theme === 'dark' || theme === 'light') {
    return theme;
  }

  return query.matches ? 'dark' : 'light';
}

export function setTheme(theme: Theme): void {
  document.documentElement.dataset.theme = theme;

  try {
    localStorage.setItem(STORAGE_KEY, theme);
  } catch (error) {
    console.warn(error);
  }

  for (const listener of listeners) {
    listener();
  }
}

export function subscribeTheme(listener: () => void): () => void {
  listeners.add(listener);

  query.addEventListener('change', listener);

  return () => {
    listeners.delete(listener);

    query.removeEventListener('change', listener);
  };
}
