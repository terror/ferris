const MAC = /Mac|iP(?:ad|hone)/.test(navigator.userAgent);

export const runShortcut = MAC ? '⌘↵' : 'Ctrl+Enter';
