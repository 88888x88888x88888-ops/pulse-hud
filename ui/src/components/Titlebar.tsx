import {
  Maximize2,
  Minimize2,
  Monitor,
  Pin,
  RefreshCw,
  Settings,
  Square,
  Download,
  X,
  Minus,
} from 'lucide-react';
import * as DropdownMenu from '@radix-ui/react-dropdown-menu';
import { COPY, formatRelativeTime } from '../lib/i18n';
import { isEmbeddedWebView, postWindowAction } from '../lib/utils';
import type { Lang, MonitorInfo, SourceStatus } from '../types';

interface TitlebarProps {
  lang: Lang;
  onToggleLang: () => void;
  monitors: MonitorInfo[];
  activeMonitor: number;
  fullscreen: boolean;
  alwaysOnTop: boolean;
  manualRefreshing: boolean;
  lastSyncIso: string | null;
  sources?: {
    github: SourceStatus;
    threads: SourceStatus;
    yoomoney: SourceStatus;
    votby?: SourceStatus;
    autoposter?: SourceStatus;
  };
  onSelectMonitor: (monitorId: number) => void;
  onToggleFullscreen: () => void;
  onToggleMaximize: () => void;
  onToggleAlwaysOnTop: () => void;
  onRefresh: () => void;
  onOpenSettings: (tab?: string) => void;
  appVersion?: string;
  availableUpdateVersion?: string | null;
}

export function Titlebar({
  lang,
  onToggleLang,
  monitors,
  activeMonitor,
  fullscreen,
  alwaysOnTop,
  manualRefreshing,
  lastSyncIso,
  sources,
  onSelectMonitor,
  onToggleFullscreen,
  onToggleMaximize,
  onToggleAlwaysOnTop,
  onRefresh,
  onOpenSettings,
  appVersion,
  availableUpdateVersion,
}: TitlebarProps) {
  const t = COPY[lang];
  const embedded = isEmbeddedWebView();

  const handleDragStart = (e: React.MouseEvent<HTMLDivElement>) => {
    if (!embedded || fullscreen) return;
    if ((e.target as HTMLElement).closest('button, [role="menuitem"], input, select')) return;
    const ipc = (window as unknown as { ipc?: { postMessage: (msg: string) => void } }).ipc;
    ipc?.postMessage('drag');
  };

  const dotColor = (s?: SourceStatus) => {
    if (!s || s.state === 'unconfigured') return 'bg-slate-400/50';
    if (s.state === 'error') return 'bg-rose-400';
    if (s.state === 'demo') return 'bg-amber-400';
    return 'bg-emerald-400';
  };

  return (
    <header
      onMouseDown={handleDragStart}
      className="h-12 shrink-0 px-4 flex items-center justify-between gap-3 border-b border-white/10 bg-[#0b1220]/70"
    >
      {/* Left: Telemetry Sigil + Name + Version + Live Sync Status */}
      <div className="flex items-center gap-3 min-w-0">
        <div className="w-7 h-7 rounded-lg bg-[#0d1525] border border-white/15 flex items-center justify-center shrink-0">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <path
              d="M3 13h3.5l2.4-6.5 3.6 11 2.6-6.2L17 13h4"
              stroke="#5EEAD4"
              strokeWidth="2.1"
              strokeLinecap="round"
              strokeLinejoin="round"
            />
            <circle cx="19.5" cy="6.5" r="2.2" fill="#A78BFA" />
          </svg>
        </div>
        <div className="flex items-baseline gap-2">
          <span className="text-sm font-semibold tracking-tight text-white whitespace-nowrap">
            {t.appName}
          </span>
          <span className="ph-tabular text-[11px] text-[#96A6BD] px-1.5 py-0.5 rounded bg-white/5 border border-white/10 whitespace-nowrap">
            v{appVersion || '1.2.8'}
          </span>
          {availableUpdateVersion && (
            <button
              type="button"
              onClick={() => onOpenSettings('updates')}
              className="t-badge-spring h-6 px-2.5 rounded-full bg-[#34D399]/18 hover:bg-[#34D399]/28 border border-[#34D399]/45 text-[11px] font-semibold text-[#34D399] inline-flex items-center gap-1 whitespace-nowrap cursor-pointer"
            >
              <Download className="w-3 h-3" />
              {lang === 'ru' ? `v${availableUpdateVersion}` : `v${availableUpdateVersion}`}
            </button>
          )}
        </div>

        {/* Compact Source Health Pills */}
        <div className="hidden lg:flex items-center gap-2 ml-2 pl-3 border-l border-white/10 text-[11px] text-[#B4C2D6]">
          <button
            type="button"
            onClick={() => onOpenSettings('github')}
            className="inline-flex items-center gap-1.5 px-2 py-1 rounded-full bg-white/[0.04] hover:bg-white/[0.08] border border-white/10 whitespace-nowrap cursor-pointer transition-colors"
            title={sources?.github.message ?? 'GitHub'}
          >
            <span className={`w-1.5 h-1.5 rounded-full ${dotColor(sources?.github)}`} />
            GitHub
          </button>
          <button
            type="button"
            onClick={() => onOpenSettings('threads')}
            className="inline-flex items-center gap-1.5 px-2 py-1 rounded-full bg-white/[0.04] hover:bg-white/[0.08] border border-white/10 whitespace-nowrap cursor-pointer transition-colors"
            title={sources?.threads.message ?? 'Threads'}
          >
            <span className={`w-1.5 h-1.5 rounded-full ${dotColor(sources?.threads)}`} />
            Threads
          </button>
          <button
            type="button"
            onClick={() => onOpenSettings('yoomoney')}
            className="inline-flex items-center gap-1.5 px-2 py-1 rounded-full bg-white/[0.04] hover:bg-white/[0.08] border border-white/10 whitespace-nowrap cursor-pointer transition-colors"
            title={sources?.yoomoney.message ?? 'YooMoney'}
          >
            <span className={`w-1.5 h-1.5 rounded-full ${dotColor(sources?.yoomoney)}`} />
            ЮMoney
          </button>
          <button
            type="button"
            onClick={() => onOpenSettings('votby')}
            className="inline-flex items-center gap-1.5 px-2 py-1 rounded-full bg-white/[0.04] hover:bg-white/[0.08] border border-white/10 whitespace-nowrap cursor-pointer transition-colors"
            title={sources?.votby?.message ?? 'votby.ru'}
          >
            <span className={`w-1.5 h-1.5 rounded-full ${dotColor(sources?.votby)}`} />
            {lang === 'ru' ? 'Вот бы!' : 'Votby'}
          </button>
          <button
            type="button"
            onClick={() => onOpenSettings('autoposter')}
            className="inline-flex items-center gap-1.5 px-2 py-1 rounded-full bg-white/[0.04] hover:bg-white/[0.08] border border-white/10 whitespace-nowrap cursor-pointer transition-colors"
            title={sources?.autoposter?.message ?? 'Autoposter'}
          >
            <span className={`w-1.5 h-1.5 rounded-full ${dotColor(sources?.autoposter)}`} />
            {lang === 'ru' ? 'Посты' : 'Queue'}
          </button>
          <span className="text-[#96A6BD] ml-1 whitespace-nowrap">
            {manualRefreshing ? t.syncing : `${t.syncedAgo}: ${formatRelativeTime(lastSyncIso, lang)}`}
          </span>
        </div>
      </div>

      {/* Right: Display Picker + Controls + RU/EN + Win32 Window Buttons */}
      <div className="flex items-center gap-1.5 shrink-0">
        {monitors.length > 0 && (
          <DropdownMenu.Root>
            <DropdownMenu.Trigger asChild>
              <button
                type="button"
                className="h-8 px-2.5 rounded-lg bg-white/[0.05] hover:bg-white/[0.1] border border-white/10 text-xs text-[#D6DFEC] hover:text-white inline-flex items-center gap-1.5 whitespace-nowrap cursor-pointer transition-colors"
                title={t.monitorLabel}
              >
                <Monitor className="w-3.5 h-3.5 text-[#5EEAD4]" />
                <span className="ph-tabular">#{activeMonitor + 1}</span>
              </button>
            </DropdownMenu.Trigger>
            <DropdownMenu.Portal>
              <DropdownMenu.Content
                sideOffset={6}
                align="end"
                className="z-50 min-w-[230px] p-1.5 rounded-xl bg-[#0e1625]/95 backdrop-blur-xl border border-white/15 shadow-2xl text-xs text-[#F4F7FB]"
              >
                <div className="px-2.5 py-1 text-[10px] font-semibold uppercase tracking-wider text-[#96A6BD]">
                  {t.monitorLabel}
                </div>
                {monitors.map((m) => (
                  <DropdownMenu.Item
                    key={m.id}
                    onSelect={() => onSelectMonitor(m.id)}
                    className={`flex items-center justify-between gap-3 px-2.5 py-2 rounded-lg cursor-pointer outline-none ${m.id === activeMonitor
                      ? 'bg-white/12 text-white font-medium'
                      : 'text-[#D6DFEC] hover:bg-white/[0.07]'
                      }`}
                  >
                    <span className="inline-flex items-center gap-2 whitespace-nowrap">
                      <Monitor className="w-3.5 h-3.5 text-[#5EEAD4]" />
                      {t.monitorLabel} {m.id + 1}
                      {m.primary ? ` (${t.primary})` : ''}
                    </span>
                    <span className="ph-tabular text-[11px] text-[#96A6BD]">
                      {m.width}×{m.height}
                    </span>
                  </DropdownMenu.Item>
                ))}
              </DropdownMenu.Content>
            </DropdownMenu.Portal>
          </DropdownMenu.Root>
        )}

        <button
          type="button"
          onClick={onToggleFullscreen}
          title={t.fullscreen}
          className={`h-8 w-8 rounded-lg border inline-flex items-center justify-center cursor-pointer transition-colors ${fullscreen
            ? 'bg-[#5EEAD4]/15 border-[#5EEAD4]/50 text-[#5EEAD4]'
            : 'bg-white/[0.05] hover:bg-white/[0.1] border-white/10 text-[#D6DFEC] hover:text-white'
            }`}
        >
          {fullscreen ? <Minimize2 className="w-3.5 h-3.5" /> : <Maximize2 className="w-3.5 h-3.5" />}
        </button>

        {embedded && (
          <button
            type="button"
            onClick={onToggleAlwaysOnTop}
            title={t.pinTop}
            className={`h-8 w-8 rounded-lg border inline-flex items-center justify-center cursor-pointer transition-colors ${alwaysOnTop
              ? 'bg-[#38BDF8]/15 border-[#38BDF8]/50 text-[#38BDF8]'
              : 'bg-white/[0.05] hover:bg-white/[0.1] border-white/10 text-[#D6DFEC] hover:text-white'
              }`}
          >
            <Pin className="w-3.5 h-3.5" />
          </button>
        )}

        <button
          type="button"
          onClick={onRefresh}
          title={t.refreshNow}
          className="h-8 w-8 rounded-lg bg-white/[0.05] hover:bg-white/[0.1] border border-white/10 text-[#D6DFEC] hover:text-white inline-flex items-center justify-center cursor-pointer transition-colors"
        >
          <RefreshCw className={`w-3.5 h-3.5 ${manualRefreshing ? 'animate-spin text-[#5EEAD4]' : ''}`} />
        </button>

        <button
          type="button"
          onClick={onToggleLang}
          className="h-8 px-2.5 rounded-lg bg-white/[0.05] hover:bg-white/[0.1] border border-white/10 text-xs font-semibold text-[#F4F7FB] whitespace-nowrap cursor-pointer transition-colors"
        >
          {lang === 'ru' ? 'RU | EN' : 'EN | RU'}
        </button>

        <button
          type="button"
          onClick={() => onOpenSettings('general')}
          title={t.openSettings}
          className="h-8 w-8 rounded-lg bg-white/[0.05] hover:bg-white/[0.1] border border-white/10 text-[#D6DFEC] hover:text-white inline-flex items-center justify-center cursor-pointer transition-colors"
        >
          <Settings className="w-3.5 h-3.5" />
        </button>

        {embedded && !fullscreen && (
          <div className="flex items-center gap-1 ml-1 pl-2 border-l border-white/10">
            <button
              type="button"
              onClick={() => void postWindowAction('minimize')}
              className="h-7 w-7 rounded-md hover:bg-white/10 text-[#B4C2D6] hover:text-white inline-flex items-center justify-center cursor-pointer"
              aria-label="Minimize"
            >
              <Minus className="w-3.5 h-3.5" />
            </button>
            <button
              type="button"
              onClick={onToggleMaximize}
              className="h-7 w-7 rounded-md hover:bg-white/10 text-[#B4C2D6] hover:text-white inline-flex items-center justify-center cursor-pointer"
              aria-label="Maximize"
            >
              <Square className="w-3 h-3" />
            </button>
            <button
              type="button"
              onClick={() => void postWindowAction('close_to_tray')}
              className="h-7 w-7 rounded-md hover:bg-rose-500/80 text-[#B4C2D6] hover:text-white inline-flex items-center justify-center cursor-pointer"
              aria-label="Close"
            >
              <X className="w-3.5 h-3.5" />
            </button>
          </div>
        )}
      </div>
    </header>
  );
}
