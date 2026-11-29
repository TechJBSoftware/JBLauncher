import { useEffect, useMemo, useRef, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { openUrl } from '@tauri-apps/plugin-opener';

import { planContext, runAction } from './lib/api';
import { EVENT_DROP, EVENT_SELECTION, SITE_URL } from './lib/constants';
import type { ContextPlan, ProgressEvent } from './lib/types';

const EMPTY: ContextPlan = { files: [], actions: [] };

function beep() {
  try {
    const ctx = new AudioContext();
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = 'sine';
    osc.frequency.value = 880;
    gain.gain.setValueAtTime(0.03, ctx.currentTime);
    gain.gain.exponentialRampToValueAtTime(0.0001, ctx.currentTime + 0.07);
    osc.connect(gain).connect(ctx.destination);
    osc.start();
    osc.stop(ctx.currentTime + 0.07);
  } catch {
    // El audio es opcional.
  }
}

export default function App() {
  const [paths, setPaths] = useState<string[]>([]);
  const [plan, setPlan] = useState<ContextPlan>(EMPTY);
  const [query, setQuery] = useState('');
  const [active, setActive] = useState(0);
  const [progress, setProgress] = useState<ProgressEvent | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    let unSelection: () => void = () => {};
    let unDrop: () => void = () => {};

    const onPaths = async (incoming: string[]) => {
      setPaths(incoming);
      setQuery('');
      setActive(0);
      setProgress(null);
      setPlan(incoming.length ? await planContext(incoming) : EMPTY);
      requestAnimationFrame(() => inputRef.current?.focus());
    };

    (async () => {
      unSelection = await listen<string[]>(EVENT_SELECTION, (e) => void onPaths(e.payload));
      unDrop = await listen<{ type: string; paths?: string[] }>(EVENT_DROP, (e) => {
        if (e.payload.type === 'drop' && Array.isArray(e.payload.paths)) {
          void onPaths(e.payload.paths);
        }
      });
    })();

    return () => {
      unSelection();
      unDrop();
    };
  }, []);

  const actions = useMemo(
    () =>
      plan.actions.filter((a) =>
        a.label.toLowerCase().includes(query.trim().toLowerCase()),
      ),
    [plan.actions, query],
  );

  async function hide() {
    setPaths([]);
    setPlan(EMPTY);
    setQuery('');
    setProgress(null);
    await getCurrentWindow().hide();
  }

  async function execute(index: number) {
    const action = actions[index];
    if (!action || !paths.length) return;

    await runAction(action.id, paths, (event) => {
      setProgress(event);
      if (event.kind === 'finished') {
        beep();
        setTimeout(() => void hide(), 650);
      }
      if (event.kind === 'failed') {
        setTimeout(() => void hide(), 1400);
      }
    });
  }

  function onKeyDown(e: React.KeyboardEvent<HTMLDivElement>) {
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      setActive((i) => (i + 1) % Math.max(actions.length, 1));
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      setActive((i) => (i - 1 + Math.max(actions.length, 1)) % Math.max(actions.length, 1));
    } else if (e.key === 'Enter') {
      e.preventDefault();
      void execute(active);
    } else if (e.key === 'Escape') {
      e.preventDefault();
      void hide();
    } else if (e.ctrlKey && ['1', '2', '3'].includes(e.key)) {
      e.preventDefault();
      void execute(Number(e.key) - 1);
    }
  }

  const percent = progress?.kind === 'progress' ? progress.percent : 0;
  const status =
    progress?.kind === 'progress'
      ? progress.message
      : progress?.kind === 'finished'
        ? 'Listo'
        : progress?.kind === 'failed'
          ? 'No se pudo completar'
          : null;

  return (
    <div
      className="h-screen w-screen p-3 text-zinc-100 antialiased select-none"
      onKeyDown={onKeyDown}
    >
      <div className="overflow-hidden rounded-2xl border border-white/10 bg-[#0b0b0f]/80 shadow-2xl shadow-black/60 backdrop-blur-2xl">
        <div className="flex items-center gap-3 px-4 py-3">
          <span className="h-2 w-2 shrink-0 rounded-full bg-indigo-400 shadow-[0_0_10px_2px_rgba(129,140,248,0.7)]" />
          <input
            ref={inputRef}
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              setActive(0);
            }}
            placeholder={
              paths.length
                ? `Acción para ${plan.files[0]?.name ?? 'archivo'}…`
                : 'Selecciona un archivo en tu explorador o arrástralo aquí'
            }
            className="w-full bg-transparent text-[15px] placeholder:text-zinc-500 focus:outline-none"
            autoFocus
          />
          <kbd className="rounded-md border border-white/10 bg-white/5 px-1.5 py-0.5 text-[10px] text-zinc-500">
            esc
          </kbd>
        </div>

        {paths.length > 0 && actions.length > 0 && (
          <div className="max-h-72 overflow-y-auto border-t border-white/5 px-2 py-2">
            {actions.map((action, i) => (
              <button
                key={action.id}
                onClick={() => void execute(i)}
                onMouseEnter={() => setActive(i)}
                className={`flex w-full items-center gap-3 rounded-xl px-3 py-2 text-left transition-colors ${
                  i === active ? 'bg-white/10' : 'hover:bg-white/5'
                }`}
              >
                <span className="flex-1">
                  <span className="block text-sm font-medium">{action.label}</span>
                  <span className="block text-[11px] text-zinc-500">{action.hint}</span>
                </span>
                <kbd className="rounded border border-white/10 bg-black/30 px-1.5 py-0.5 text-[10px] text-zinc-400">
                  {action.shortcut}
                </kbd>
              </button>
            ))}
          </div>
        )}

        {paths.length === 0 && (
          <div className="border-t border-white/5 px-4 py-3 text-xs text-zinc-500">
            Pulsa <span className="text-zinc-300">Alt + Space</span> sobre un archivo seleccionado
            o suéltalo aquí.
          </div>
        )}

        {status && (
          <div className="border-t border-white/5 px-4 py-2">
            <div className="mb-1.5 flex justify-between text-[10px] text-zinc-400">
              <span className="max-w-[80%] truncate">{status}</span>
              <span>{percent}%</span>
            </div>
            <div className="h-0.5 overflow-hidden rounded-full bg-white/10">
              <div
                className="h-full rounded-full bg-indigo-400 transition-all duration-200"
                style={{ width: `${percent}%` }}
              />
            </div>
          </div>
        )}

        <div className="flex justify-end border-t border-white/5 px-4 py-1.5">
          <button
            onClick={() => void openUrl(SITE_URL)}
            className="text-[10px] tracking-wide text-zinc-600 transition-colors hover:text-zinc-300"
          >
            JB Launcher · by JB Software
          </button>
        </div>
      </div>
    </div>
  );
}