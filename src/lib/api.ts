import { Channel, invoke } from '@tauri-apps/api/core';
import type { ContextPlan, HistoryEntry, ProgressEvent } from './types';

export const planContext = (paths: string[]) =>
  invoke<ContextPlan>('plan_context', { paths });

export async function runAction( actionId: string, paths: string[], onEvent: (event: ProgressEvent) => void) {
  const channel = new Channel<ProgressEvent>();
  channel.onmessage = onEvent;
  return invoke<string>('run_action', { actionId, paths, onProgress: channel });
}

export const cancelAction = () => invoke<void>('cancel_action');
export const getHistory = () => invoke<HistoryEntry[]>('get_history');
export const clearHistory = () => invoke<void>('clear_history');