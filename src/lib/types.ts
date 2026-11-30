export type SelectedFile = { path: string; name: string; ext: string };
export type ActionDef = { id: string; label: string; hint: string; shortcut: string };
export type ContextPlan = { files: SelectedFile[]; actions: ActionDef[] };

export type ProgressEvent =
  | { kind: 'started'; actionId: string; output: string }
  | { kind: 'progress'; percent: number; message: string }
  | { kind: 'finished'; output: string }
  | { kind: 'failed'; message: string };

export type HistoryEntry = {
  id: string;
  timestamp: number;
  actionId: string;
  actionLabel: string;
  files: string[];
  output: string;
  status: string;
  durationMs: number;
};