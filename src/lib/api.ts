import { Channel, invoke } from '@tauri-apps/api/core';
import type { ContextPlan, ProgressEvent } from './types';

export const planContext = (paths: string[]) =>
  invoke<ContextPlan>('plan_context', { paths });

export async function runAction(
  actionId: string,
  paths: string[],
  onEvent: (event: ProgressEvent) => void,
) {
  const channel = new Channel<ProgressEvent>();
  channel.onmessage = onEvent;
  return invoke<string>('run_action', { actionId, paths, onProgress: channel });
}