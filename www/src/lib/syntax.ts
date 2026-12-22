import { highlightCode, tagHighlighter, tags } from '@lezer/highlight';
import { parser } from '@lezer/rust';

export const SYNTAX = [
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
];

const highlighter = tagHighlighter(
  SYNTAX.map(({ color, tag }) => ({ class: color, tag }))
);

export function highlight(code: string): { color: string; text: string }[][] {
  const lines: { color: string; text: string }[][] = [[]];

  highlightCode(
    code,
    parser.parse(code),
    highlighter,
    (text, color) => {
      lines.at(-1)!.push({ color, text });
    },
    () => {
      lines.push([]);
    }
  );

  return lines;
}
