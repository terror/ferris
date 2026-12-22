const MAC = /Mac|iP(?:ad|hone)/.test(navigator.userAgent);

export const formatShortcut = MAC ? '⌘S' : 'Ctrl+S';

export const runShortcut = MAC ? '⌘↵' : 'Ctrl+Enter';
