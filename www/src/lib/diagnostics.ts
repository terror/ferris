import {
  type Action,
  type Diagnostic,
  forEachDiagnostic,
  setDiagnostics,
} from '@codemirror/lint';
import {
  ChangeSet,
  StateEffect,
  StateField,
  type Text,
} from '@codemirror/state';
import type { EditorView } from '@codemirror/view';

const FILE = 'main.rs';

export interface Span {
  column_end: number;
  column_start: number;
  expansion: { span: Span } | null;
  file_name: string;
  is_primary: boolean;
  label: string | null;
  line_end: number;
  line_start: number;
  suggested_replacement: string | null;
  suggestion_applicability: string | null;
}

export interface CompilerDiagnostic {
  children: { level: string; message: string; spans: Span[] }[];
  code: { code: string } | null;
  level: string;
  message: string;
  rendered: string | null;
  spans: Span[];
}

const resetEdits = StateEffect.define();

export const edits = StateField.define<ChangeSet>({
  create: ({ doc }) => ChangeSet.empty(doc.length),
  update: (value, { changes, effects }) =>
    effects.some((effect) => effect.is(resetEdits))
      ? ChangeSet.empty(changes.newLength)
      : value.compose(changes),
});

function offset(doc: Text, line: number, column: number): number {
  const { from, text } = doc.line(Math.min(line, doc.lines));

  return (
    from +
    Array.from(text)
      .slice(0, column - 1)
      .join('').length
  );
}

function resolve(doc: Text, span: Span): { from: number; to: number } | null {
  let current: Span | undefined = span;

  while (current && current.file_name !== FILE) {
    current = current.expansion?.span;
  }

  return current
    ? {
        from: offset(doc, current.line_start, current.column_start),
        to: offset(doc, current.line_end, current.column_end),
      }
    : null;
}

function severity(level: string): Diagnostic['severity'] {
  if (level.startsWith('error')) {
    return 'error';
  }

  return level === 'warning' ? 'warning' : 'info';
}

function dismiss(view: EditorView, action: Action): void {
  const remaining: Diagnostic[] = [];

  forEachDiagnostic(view.state, (diagnostic, from, to) => {
    if (!diagnostic.actions?.includes(action)) {
      remaining.push({ ...diagnostic, from, to });
    }
  });

  view.dispatch(setDiagnostics(view.state, remaining));
}

function actions(doc: Text, { children }: CompilerDiagnostic): Action[] {
  return children.flatMap(({ message, spans }) => {
    const changes = spans.flatMap((span) => {
      const { file_name, suggested_replacement: insert } = span;

      const range = resolve(doc, span);

      return range &&
        file_name === FILE &&
        insert !== null &&
        span.suggestion_applicability !== 'HasPlaceholders'
        ? [{ ...range, insert }]
        : [];
    });

    if (changes.length < spans.length) {
      return [];
    }

    const ranges = new Set(changes.map(({ from, to }) => `${from}-${to}`));

    const fixes =
      ranges.size === changes.length
        ? [changes]
        : ranges.size === 1
          ? changes.map((change) => [change])
          : [];

    return fixes
      .filter((fix) => fix.length > 0)
      .map((fix) => {
        const edit = ChangeSet.of(fix, doc.length);

        const inserted = fix.length === 1 ? fix[0].insert.trim() : '';

        const action: Action = {
          apply(view) {
            view.dispatch({
              changes: edit.map(view.state.field(edits)),
              userEvent: 'input.fix',
            });

            dismiss(view, action);
          },
          name: inserted ? `${message}: ${inserted}` : message,
        };

        return action;
      });
  });
}

function convert(doc: Text, diagnostics: CompilerDiagnostic[]): Diagnostic[] {
  return diagnostics.flatMap((diagnostic) => {
    const { children, code, level, message, spans } = diagnostic;

    const notes = children.map(({ level, message }) => `${level}: ${message}`);

    const shared = actions(doc, diagnostic);

    return spans
      .filter(({ is_primary }) => is_primary)
      .flatMap((span) => {
        const range = resolve(doc, span);

        return range
          ? [
              {
                ...range,
                actions: shared,
                message: [message, ...notes].join('\n'),
                severity: severity(level),
                source: code?.code,
              },
            ]
          : [];
      });
  });
}

export function showDiagnostics(
  view: EditorView,
  source: string,
  diagnostics: CompilerDiagnostic[]
): void {
  const { doc } = view.state;

  view.dispatch(
    setDiagnostics(
      view.state,
      doc.toString() === source ? convert(doc, diagnostics) : []
    ),
    { effects: resetEdits.of(null) }
  );
}
