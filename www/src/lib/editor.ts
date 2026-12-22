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
});

export function createEditor(
  parent: HTMLElement,
  doc: string,
  { onChange, onRun }: { onChange: (doc: string) => void; onRun: () => void }
): EditorView {
  return new EditorView({
    doc,
    extensions: [
      bracketMatching(),
      closeBrackets(),
      drawSelection(),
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
        ...closeBracketsKeymap,
        ...defaultKeymap,
        ...historyKeymap,
        indentWithTab,
      ]),
      lineNumbers(),
      rust(),
      syntaxHighlighting(highlightStyle),
      theme,
    ],
    parent,
  });
}
