import { edits } from '@/lib/diagnostics';
import { closeBrackets, closeBracketsKeymap } from '@codemirror/autocomplete';
import {
  defaultKeymap,
  history,
  historyKeymap,
  indentWithTab,
} from '@codemirror/commands';
import { rust } from '@codemirror/lang-rust';
import {
  bracketMatching,
  HighlightStyle,
  indentOnInput,
  indentUnit,
  syntaxHighlighting,
} from '@codemirror/language';
import { lintGutter, lintKeymap } from '@codemirror/lint';
import {
  drawSelection,
  EditorView,
  highlightActiveLine,
  highlightActiveLineGutter,
  keymap,
  lineNumbers,
} from '@codemirror/view';
import { tags } from '@lezer/highlight';

const highlightStyle = HighlightStyle.define([
  { color: 'var(--syntax-comment)', tag: tags.comment },
  {
    color: 'var(--syntax-function)',
    tag: [
      tags.function(tags.propertyName),
      tags.function(tags.variableName),
      tags.macroName,
    ],
  },
  { color: 'var(--syntax-keyword)', tag: [tags.keyword, tags.self] },
  {
    color: 'var(--syntax-literal)',
    tag: [tags.bool, tags.number],
  },
  { color: 'var(--syntax-meta)', tag: [tags.labelName, tags.meta] },
  {
    color: 'var(--syntax-string)',
    tag: [tags.character, tags.escape, tags.string],
  },
  { color: 'var(--syntax-type)', tag: tags.typeName },
]);

const theme = EditorView.theme({
  '&': { backgroundColor: 'transparent', height: '100%' },
  '&.cm-focused': { outline: 'none' },
  '&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground':
    { backgroundColor: 'var(--selection)' },
  '.cm-activeLine, .cm-activeLineGutter': {
    backgroundColor: 'var(--active-line)',
  },
  '.cm-content': { caretColor: 'var(--foreground)', padding: '12px 0' },
  '.cm-cursor': { borderLeftColor: 'var(--foreground)' },
  '.cm-diagnostic': {
    borderLeftWidth: '3px',
    fontFamily: 'var(--font-sans)',
    padding: '6px 10px',
    whiteSpace: 'pre-wrap',
  },
  '.cm-diagnosticAction': {
    backgroundColor: 'var(--primary)',
    borderRadius: 'var(--radius-sm)',
    color: 'var(--primary-foreground)',
    margin: '6px 6px 0 0',
    padding: '2px 8px',
  },
  '.cm-gutters': {
    backgroundColor: 'var(--background)',
    border: 'none',
    color: 'var(--muted-foreground)',
  },
  '.cm-scroller': {
    fontFamily: 'var(--font-mono)',
    fontSize: '0.875rem',
    lineHeight: '1.5rem',
  },
  '.cm-tooltip': {
    backgroundColor: 'var(--popover)',
    border: '1px solid var(--border)',
    borderRadius: 'var(--radius-md)',
    color: 'var(--popover-foreground)',
    maxWidth: '36rem',
    overflow: 'hidden',
  },
});

export function createEditor(
  parent: HTMLElement,
  doc: string,
  {
    onChange,
    onFormat,
    onRun,
  }: {
    onChange: (doc: string) => void;
    onFormat: () => void;
    onRun: () => void;
  }
): EditorView {
  return new EditorView({
    doc,
    extensions: [
      bracketMatching(),
      closeBrackets(),
      drawSelection(),
      edits,
      EditorView.contentAttributes.of({ 'aria-label': 'Code' }),
      EditorView.updateListener.of(({ docChanged, state }) => {
        if (docChanged) {
          onChange(state.doc.toString());
        }
      }),
      highlightActiveLine(),
      highlightActiveLineGutter(),
      history(),
      indentOnInput(),
      indentUnit.of('    '),
      keymap.of([
        {
          key: 'Mod-Enter',
          run: () => {
            onRun();
            return true;
          },
        },
        {
          key: 'Mod-s',
          preventDefault: true,
          run: () => {
            onFormat();
            return true;
          },
        },
        ...closeBracketsKeymap,
        ...defaultKeymap,
        ...historyKeymap,
        ...lintKeymap,
        indentWithTab,
      ]),
      lineNumbers(),
      lintGutter(),
      rust(),
      syntaxHighlighting(highlightStyle),
      theme,
    ],
    parent,
  });
}

export function replaceCode(
  view: EditorView,
  code: string,
  replacement: string
): void {
  const { doc, selection } = view.state;

  if (doc.toString() !== code || code === replacement) {
    return;
  }

  const line = doc.lineAt(selection.main.head);

  const column = selection.main.head - line.from;

  const shortest = Math.min(code.length, replacement.length);

  let prefix = 0;

  while (prefix < shortest && code[prefix] === replacement[prefix]) {
    prefix += 1;
  }

  let suffix = 0;

  while (
    suffix < shortest - prefix &&
    code.at(-suffix - 1) === replacement.at(-suffix - 1)
  ) {
    suffix += 1;
  }

  const changes = view.state.changes({
    from: prefix,
    insert: replacement.slice(prefix, replacement.length - suffix),
    to: code.length - suffix,
  });

  const next = changes.apply(doc);

  const target = next.line(Math.min(line.number, next.lines));

  view.dispatch({
    changes,
    scrollIntoView: true,
    selection: { anchor: Math.min(target.from + column, target.to) },
    userEvent: 'input.format',
  });
}
