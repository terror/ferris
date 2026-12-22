const ESCAPE = '\u001B';

const BELL = '\u0007';

const PENDING_LIMIT = 4096;

const NAMES = [
  'black',
  'red',
  'green',
  'yellow',
  'blue',
  'magenta',
  'cyan',
  'white',
];

export interface Style {
  background?: string;
  bold?: boolean;
  dim?: boolean;
  foreground?: string;
  italic?: boolean;
  underline?: boolean;
}

export interface Segment {
  style: Style;
  text: string;
}

function indexedColor(index: number): string {
  if (index < 16) {
    return index === 8
      ? 'var(--muted-foreground)'
      : `var(--ansi-${NAMES[index % 8]})`;
  }

  if (index >= 232) {
    const level = (index - 232) * 10 + 8;

    return `rgb(${level} ${level} ${level})`;
  }

  const [red, green, blue] = [36, 6, 1].map((divisor) => {
    const level = Math.floor((index - 16) / divisor) % 6;

    return level === 0 ? 0 : level * 40 + 55;
  });

  return `rgb(${red} ${green} ${blue})`;
}

function extendedColor(codes: number[]): string | undefined {
  const [mode, ...values] = codes.splice(0, codes[0] === 2 ? 4 : 2);

  if (values.some((value) => !(value >= 0 && value <= 255))) {
    return undefined;
  }

  if (mode === 2 && values.length === 3) {
    return `rgb(${values.join(' ')})`;
  }

  return mode === 5 && values.length === 1
    ? indexedColor(values[0])
    : undefined;
}

function applyCodes(style: Style, parameters: string): Style {
  const codes = parameters.split(/[:;]/).map(Number);

  let next = style;

  while (codes.length > 0) {
    const code = codes.shift()!;

    if (code === 0) {
      next = {};
    } else if (code === 1) {
      next = { ...next, bold: true };
    } else if (code === 2) {
      next = { ...next, dim: true };
    } else if (code === 3) {
      next = { ...next, italic: true };
    } else if (code === 4) {
      next = { ...next, underline: true };
    } else if (code === 22) {
      next = { ...next, bold: undefined, dim: undefined };
    } else if (code === 23) {
      next = { ...next, italic: undefined };
    } else if (code === 24) {
      next = { ...next, underline: undefined };
    } else if (code >= 30 && code <= 37) {
      next = { ...next, foreground: indexedColor(code - 30) };
    } else if (code === 38) {
      next = { ...next, foreground: extendedColor(codes) };
    } else if (code === 39) {
      next = { ...next, foreground: undefined };
    } else if (code >= 40 && code <= 47) {
      next = { ...next, background: indexedColor(code - 40) };
    } else if (code === 48) {
      next = { ...next, background: extendedColor(codes) };
    } else if (code === 49) {
      next = { ...next, background: undefined };
    } else if (code >= 90 && code <= 97) {
      next = { ...next, foreground: indexedColor(code - 82) };
    } else if (code >= 100 && code <= 107) {
      next = { ...next, background: indexedColor(code - 92) };
    }
  }

  return next;
}

function sequenceLength(text: string): number | undefined {
  if (text.length < 2) {
    return undefined;
  }

  if (text[1] === '[') {
    const end = text.slice(2).search(/[@-~]/);

    return end === -1 ? undefined : end + 3;
  }

  if (text[1] === ']') {
    const ends = [
      [BELL, 1],
      [`${ESCAPE}\\`, 2],
    ] as const;

    return ends
      .map(([terminator, length]) => {
        const index = text.indexOf(terminator, 2);

        return index === -1 ? undefined : index + length;
      })
      .filter((end) => end !== undefined)
      .toSorted((a, b) => a - b)
      .at(0);
  }

  return 2;
}

export class AnsiDecoder {
  private readonly decoder = new TextDecoder();

  private pending = '';

  private style: Style = {};

  decode(bytes: Uint8Array): Segment[] {
    return this.parse(this.decoder.decode(bytes, { stream: true }));
  }

  parse(text: string): Segment[] {
    const segments: Segment[] = [];

    const push = (text: string) => {
      if (text) {
        segments.push({ style: this.style, text });
      }
    };

    let rest = this.pending + text;

    this.pending = '';

    for (;;) {
      const start = rest.indexOf(ESCAPE);

      if (start === -1) {
        push(rest);
        return segments;
      }

      push(rest.slice(0, start));

      rest = rest.slice(start);

      const length = sequenceLength(rest);

      if (length === undefined) {
        if (rest.length > PENDING_LIMIT) {
          push(rest.slice(1));
        } else {
          this.pending = rest;
        }

        return segments;
      }

      if (rest[1] === '[' && rest[length - 1] === 'm') {
        this.style = applyCodes(this.style, rest.slice(2, length - 1));
      }

      rest = rest.slice(length);
    }
  }
}
