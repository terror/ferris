import type { CompilerDiagnostic } from '@/lib/diagnostics';

export type CheckRequest = { code: string, };

export type CheckResponse = { diagnostics: CompilerDiagnostic[], };

export type ClientMessage = { "kind": "eof" } | { "kind": "run", code: string, task: Task, } | { "kind": "stdin", data: string, };

export type Completion = { execution: string | null, outcome: Outcome, };

export type Execution = { compiled: boolean, duration: number, outcome: Outcome, output: Array<Output>, task: Task, };

export type Outcome = { "kind": "busy" } | { "kind": "error" } | { "kind": "exhausted" } | { "kind": "exit", code: number, } | { "kind": "output-limit" } | { "kind": "rate-limited" } | { "kind": "timeout" };

export type Output = { data: string, stream: Stream, };

export type ServerMessage = { "kind": "compiled" } | { "kind": "finished" } & Completion | { "kind": "started" } | { "kind": "starting" } | { "kind": "waiting" };

export type Snippet = { code: string, execution: Execution | null, };

export type SnippetRequest = { code: string, execution: string | null, };

export type Stream = "diagnostic" | "stderr" | "stdin" | "stdout";

export type Task = "assembly" | "clippy" | "expand" | "format" | "miri" | "run" | "test";
