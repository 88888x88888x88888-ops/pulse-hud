import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type * as echartsType from 'echarts/core';
import { Lock, RotateCcw } from 'lucide-react';
import { Titlebar } from './components/Titlebar';
import { FilterBar } from './components/FilterBar';
import { TimelineScrubber } from './components/TimelineScrubber';
import { KpiGrid } from './components/KpiGrid';
import { MainTrendChart } from './components/MainTrendChart';
import { ModularGrid, type ModularModuleItem } from './components/ModularGrid';
import { RepoDonutCard } from './components/RepoDonutCard';
import { ReleasesCard } from './components/ReleasesCard';
import { ThreadsCard } from './components/ThreadsCard';
import { DonationsCard } from './components/DonationsCard';
import { VotbyCard } from './components/VotbyCard';
import { AutoposterCard } from './components/AutoposterCard';
import { HudView } from './components/HudView';
import { SettingsDialog } from './components/SettingsDialog';
import { useDashboard } from './hooks/useDashboard';
import { sliceSeriesToIndex } from './lib/analytics';
import { COPY } from './lib/i18n';
import {
  DEFAULT_ANALYTICS_LAYOUT,
  DEFAULT_HUD_LAYOUT,
  type GridItemLayout,
  type SavedLayouts,
  mergeWithDefaults,
  parseSavedLayouts,
} from './lib/layout';
import { isEmbeddedWebView, postWindowAction } from './lib/utils';
import type { Lang, Period, ViewMode } from './types';

const LAYOUTS_STORAGE_KEY = 'pulsehud_layouts_v1';
const PREFS_STORAGE_KEY = 'pulsehud_prefs_v1';

const VALID_PERIODS: Period[] = ['7d', '30d', '90d', '1y', 'all'];

interface LocalUiPrefs {
  viewMode?: ViewMode;
  period?: Period;
  selectedRepo?: string;
}

function readLocalPrefs(): LocalUiPrefs {
  try {
    const raw = localStorage.getItem(PREFS_STORAGE_KEY);
    if (!raw) return {};
    const parsed = JSON.parse(raw) as LocalUiPrefs;
    return parsed && typeof parsed === 'object' ? parsed : {};
  } catch {
    return {};
  }
}

function writeLocalPrefs(patch: Partial<LocalUiPrefs>) {
  try {
    const next = { ...readLocalPrefs(), ...patch };
    localStorage.setItem(PREFS_STORAGE_KEY, JSON.stringify(next));
  } catch {
    // ignore storage errors
  }
}

function readLocalLayouts(): SavedLayouts {
  try {
    return parseSavedLayouts(localStorage.getItem(LAYOUTS_STORAGE_KEY));
  } catch {
    return {};
  }
}

export function App() {
  const initialQuery = useMemo(() => new URLSearchParams(window.location.search), []);
  const qView = initialQuery.get('view');
  const qLang = initialQuery.get('lang');
  const initialPrefs = useMemo(() => readLocalPrefs(), []);

  const [period, setPeriod] = useState<Period>(
    initialPrefs.period && VALID_PERIODS.includes(initialPrefs.period) ? initialPrefs.period : '30d',
  );
  const [selectedRepo, setSelectedRepo] = useState<string>(initialPrefs.selectedRepo || 'all');
  const [viewMode, setViewMode] = useState<ViewMode>(
    qView === 'hud' || qView === 'analytics'
      ? qView
      : initialPrefs.viewMode === 'hud'
        ? 'hud'
        : 'analytics',
  );
  const [lang, setLang] = useState<Lang>(qLang === 'en' ? 'en' : 'ru');
  const prefsHydratedRef = useRef(false);
  const [fullscreen, setFullscreen] = useState(false);
  const [maximized, setMaximized] = useState(false);
  const [alwaysOnTop, setAlwaysOnTop] = useState(false);
  const [activeMonitor, setActiveMonitor] = useState(0);

  const [settingsOpen, setSettingsOpen] = useState(false);
  const [settingsTab, setSettingsTab] = useState<string>('general');

  const [scrubberEnd, setScrubberEnd] = useState<number>(9999);
  const [playing, setPlaying] = useState(false);
  const [layoutEditing, setLayoutEditing] = useState(false);
  const [exportStatus, setExportStatus] = useState<'idle' | 'saving' | 'saved' | 'error'>('idle');
  const exportResetTimerRef = useRef<number | null>(null);
  const [savedLayouts, setSavedLayouts] = useState<SavedLayouts>(() => readLocalLayouts());
  const lastServerLayoutsRef = useRef<string | null>(null);
  const mainChartRef = useRef<echartsType.ECharts | null>(null);

  const {
    data,
    config,
    monitors,
    manualRefreshing,
    triggerManualRefresh,
    saveConfig,
  } = useDashboard(period, selectedRepo, lang);

  // Sync defaults once config loads (respecting optional URL overrides for kiosk/multi-screen links)
  useEffect(() => {
    if (!config || prefsHydratedRef.current) return;
    prefsHydratedRef.current = true;
    if (qLang !== 'ru' && qLang !== 'en') setLang(config.lang);
    if (qView !== 'analytics' && qView !== 'hud') {
      setViewMode(config.default_view);
      writeLocalPrefs({ viewMode: config.default_view });
    }
    if (config.default_period && VALID_PERIODS.includes(config.default_period)) {
      setPeriod(config.default_period);
      writeLocalPrefs({ period: config.default_period });
    }
    if (config.default_repo) {
      setSelectedRepo(config.default_repo);
      writeLocalPrefs({ selectedRepo: config.default_repo });
    }
    setActiveMonitor(config.default_monitor);
    setFullscreen(config.fullscreen_on_start);
    setAlwaysOnTop(config.always_on_top);
  }, [config, qLang, qView]);

  // Hydrate saved modular grid layouts from config.json when present
  useEffect(() => {
    if (!config) return;
    const raw = config.layouts_json ?? '';
    if (lastServerLayoutsRef.current === raw) return;
    lastServerLayoutsRef.current = raw;
    if (raw.trim()) {
      setSavedLayouts(parseSavedLayouts(raw));
      try {
        localStorage.setItem(LAYOUTS_STORAGE_KEY, raw);
      } catch {
        // ignore storage quota errors
      }
    }
  }, [config]);

  // Reset timeline scrubber when series length changes
  const seriesLength = data?.series.length ?? 0;
  useEffect(() => {
    setScrubberEnd(seriesLength);
    setPlaying(false);
  }, [seriesLength, period, selectedRepo]);

  // Timeline animation loop
  useEffect(() => {
    if (!playing || seriesLength < 2) return;
    const id = window.setInterval(() => {
      setScrubberEnd((prev) => {
        if (prev >= seriesLength) {
          setPlaying(false);
          return seriesLength;
        }
        return prev + 1;
      });
    }, 180);
    return () => window.clearInterval(id);
  }, [playing, seriesLength]);

  // Detect Aero Snap / taskbar maximize so backdrop becomes opaque without translucent bleed-through
  useEffect(() => {
    const checkMax = () => {
      const isMax =
        window.outerWidth >= window.screen.availWidth - 4 &&
        window.outerHeight >= window.screen.availHeight - 4;
      setMaximized(isMax);
    };
    window.addEventListener('resize', checkMax);
    checkMax();
    return () => window.removeEventListener('resize', checkMax);
  }, []);

  // Keyboard shortcuts (F11, Ctrl+R, Ctrl+1..3)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'F11') {
        e.preventDefault();
        setFullscreen((f) => {
          const next = !f;
          void postWindowAction('fullscreen', { value: next });
          return next;
        });
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'r') {
        e.preventDefault();
        void triggerManualRefresh('all');
      } else if ((e.ctrlKey || e.metaKey) && ['1', '2', '3'].includes(e.key)) {
        const idx = Number(e.key) - 1;
        if (idx < monitors.length) {
          e.preventDefault();
          setActiveMonitor(idx);
          void postWindowAction('move_monitor', { monitor_id: idx });
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [monitors.length, triggerManualRefresh]);

  const visibleSeries = useMemo(
    () => (data ? sliceSeriesToIndex(data.series, scrubberEnd) : []),
    [data, scrubberEnd],
  );

  const hudLayout = useMemo(
    () => mergeWithDefaults(savedLayouts.hud, DEFAULT_HUD_LAYOUT),
    [savedLayouts.hud],
  );
  const analyticsLayout = useMemo(
    () => mergeWithDefaults(savedLayouts.analytics, DEFAULT_ANALYTICS_LAYOUT),
    [savedLayouts.analytics],
  );

  const handleLayoutLiveChange = useCallback((mode: ViewMode, next: GridItemLayout[]) => {
    setSavedLayouts((prev) => ({ ...prev, [mode]: next }));
  }, []);

  const persistLayoutsObject = useCallback(
    (nextSaved: SavedLayouts) => {
      const hasAny = Boolean(nextSaved.hud?.length || nextSaved.analytics?.length);
      const raw = hasAny ? JSON.stringify(nextSaved) : '';
      lastServerLayoutsRef.current = raw;
      setSavedLayouts(nextSaved);
      try {
        if (raw) localStorage.setItem(LAYOUTS_STORAGE_KEY, raw);
        else localStorage.removeItem(LAYOUTS_STORAGE_KEY);
      } catch {
        // ignore storage quota errors
      }
      void saveConfig({ layouts_json: raw });
    },
    [saveConfig],
  );

  const handleLayoutCommit = useCallback(
    (mode: ViewMode, next: GridItemLayout[]) => {
      const nextSaved: SavedLayouts = { ...savedLayouts, [mode]: next };
      persistLayoutsObject(nextSaved);
    },
    [savedLayouts, persistLayoutsObject],
  );

  const handleResetLayout = useCallback(() => {
    const nextSaved: SavedLayouts = { ...savedLayouts };
    delete nextSaved[viewMode];
    persistLayoutsObject(nextSaved);
  }, [savedLayouts, viewMode, persistLayoutsObject]);

  const handleToggleLang = () => {
    const next: Lang = lang === 'ru' ? 'en' : 'ru';
    setLang(next);
    void saveConfig({ lang: next });
  };

  const handleChangeView = (next: ViewMode) => {
    setViewMode(next);
    writeLocalPrefs({ viewMode: next });
    void saveConfig({ default_view: next });
  };

  const handleChangePeriod = (next: Period) => {
    setPeriod(next);
    writeLocalPrefs({ period: next });
    void saveConfig({ default_period: next });
  };

  const handleChangeRepo = (next: string) => {
    setSelectedRepo(next);
    writeLocalPrefs({ selectedRepo: next });
    void saveConfig({ default_repo: next });
  };

  const handleSelectMonitor = (id: number) => {
    setActiveMonitor(id);
    void postWindowAction('move_monitor', { monitor_id: id });
  };

  const handleToggleFullscreen = () => {
    const next = !fullscreen;
    setFullscreen(next);
    void postWindowAction('fullscreen', { value: next });
  };

  const handleToggleMaximize = () => {
    setMaximized((m) => !m);
    void postWindowAction('maximize');
  };

  const handleToggleAlwaysOnTop = () => {
    const next = !alwaysOnTop;
    setAlwaysOnTop(next);
    void postWindowAction('always_on_top', { value: next });
  };

  const handleExportPng = async () => {
    const chartUrl = mainChartRef.current?.getDataURL({
      type: 'png',
      pixelRatio: 2,
      backgroundColor: '#09101d',
    });
    const filename = `pulsehud-${period}-${new Date().toISOString().slice(0, 10)}.png`;
    if (exportResetTimerRef.current !== null) {
      window.clearTimeout(exportResetTimerRef.current);
      exportResetTimerRef.current = null;
    }
    try {
      const resp = await fetch('/api/export/png', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          mode: 'window',
          filename,
          data_url: chartUrl,
        }),
      });
      if (!resp.ok) {
        throw new Error(`HTTP ${resp.status}`);
      }
      setExportStatus('saved');
      exportResetTimerRef.current = window.setTimeout(() => {
        setExportStatus('idle');
      }, 2600);
    } catch {
      if (chartUrl) {
        const a = document.createElement('a');
        a.href = chartUrl;
        a.download = filename;
        a.click();
      }
      setExportStatus('idle');
    }
  };

  const t = COPY[lang];
  const shellClass = [
    'ph-shell',
    fullscreen || maximized ? 'ph-shell--edge' : '',
    !isEmbeddedWebView() ? 'ph-shell--browser' : '',
  ]
    .filter(Boolean)
    .join(' ');

  const latestSyncIso =
    data?.sources.github.last_sync_at ||
    data?.sources.threads.last_sync_at ||
    data?.sources.yoomoney.last_sync_at ||
    data?.sources.votby?.last_sync_at ||
    data?.sources.autoposter?.last_sync_at ||
    data?.generated_at ||
    null;

  return (
    <div className={shellClass}>
      <Titlebar
        lang={lang}
        onToggleLang={handleToggleLang}
        monitors={monitors}
        activeMonitor={activeMonitor}
        fullscreen={fullscreen}
        alwaysOnTop={alwaysOnTop}
        manualRefreshing={manualRefreshing}
        lastSyncIso={latestSyncIso}
        sources={data?.sources}
        onSelectMonitor={handleSelectMonitor}
        onToggleFullscreen={handleToggleFullscreen}
        onToggleMaximize={handleToggleMaximize}
        onToggleAlwaysOnTop={handleToggleAlwaysOnTop}
        onRefresh={() => void triggerManualRefresh('all')}
        onOpenSettings={(tab = 'general') => {
          setSettingsTab(tab);
          setSettingsOpen(true);
        }}
        appVersion={data?.app_version}
        availableUpdateVersion={
          data?.available_update?.available ? data.available_update.latest_version : null
        }
      />

      <main className="flex-1 min-h-0 flex flex-col px-4 sm:px-6 py-4 gap-3.5 ph-scroll">
        {data ? (
          <>
            <FilterBar
              lang={lang}
              period={period}
              selectedRepo={selectedRepo}
              reposList={data.repos_list}
              viewMode={viewMode}
              demoMode={data.demo_mode}
              githubUsername={config?.github_username || ''}
              layoutEditing={layoutEditing}
              exportStatus={exportStatus}
              onChangePeriod={handleChangePeriod}
              onChangeRepo={handleChangeRepo}
              onChangeView={handleChangeView}
              onExportPng={() => void handleExportPng()}
              onToggleLayoutEdit={() => setLayoutEditing((v) => !v)}
            />

            {layoutEditing && (
              <div className="rounded-xl border border-[#5EEAD4]/35 bg-[#5EEAD4]/10 px-3.5 py-2 text-xs text-[#CCFBF1] flex items-center justify-between gap-2 shrink-0">
                <span>{t.layoutHint}</span>
                <div className="flex items-center gap-2 shrink-0">
                  {Boolean(savedLayouts[viewMode]?.length) && (
                    <button
                      type="button"
                      onClick={handleResetLayout}
                      className="px-2.5 py-1 rounded-full bg-white/[0.08] hover:bg-white/[0.16] border border-white/20 text-[#F4F7FB] font-medium inline-flex items-center gap-1 whitespace-nowrap cursor-pointer"
                    >
                      <RotateCcw className="w-3 h-3" />
                      {t.resetLayout}
                    </button>
                  )}
                  <button
                    type="button"
                    onClick={() => setLayoutEditing(false)}
                    className="px-2.5 py-1 rounded-full bg-[#5EEAD4]/20 hover:bg-[#5EEAD4]/35 border border-[#5EEAD4]/50 text-[#5EEAD4] font-semibold inline-flex items-center gap-1 whitespace-nowrap cursor-pointer"
                  >
                    <Lock className="w-3 h-3" />
                    {t.lockLayout}
                  </button>
                </div>
              </div>
            )}

            {data.demo_mode && viewMode !== 'hud' && (
              <div className="rounded-xl border border-amber-400/25 bg-amber-400/10 px-3.5 py-2 text-xs text-amber-200 flex items-center justify-between gap-2 shrink-0">
                <span>{t.demoBanner}</span>
                <button
                  type="button"
                  onClick={() => {
                    setSettingsTab('general');
                    setSettingsOpen(true);
                  }}
                  className="font-semibold underline whitespace-nowrap cursor-pointer"
                >
                  {t.openSettings}
                </button>
              </div>
            )}

            {viewMode === 'hud' ? (
              <HudView
                lang={lang}
                data={data}
                visibleSeries={visibleSeries}
                layout={hudLayout}
                layoutEditing={layoutEditing}
                checkingVotby={manualRefreshing}
                onChangeLayout={(next) => handleLayoutLiveChange('hud', next)}
                onCommitLayout={(next) => handleLayoutCommit('hud', next)}
                onCheckVotby={() => void triggerManualRefresh('votby')}
                onOpenVotbySettings={() => {
                  setSettingsTab('votby');
                  setSettingsOpen(true);
                }}
                onCheckAutoposter={() => void triggerManualRefresh('autoposter')}
                onOpenAutoposterSettings={() => {
                  setSettingsTab('autoposter');
                  setSettingsOpen(true);
                }}
                onChartReady={(inst) => {
                  mainChartRef.current = inst;
                }}
              />
            ) : (
              <>
                <TimelineScrubber
                  lang={lang}
                  series={data.series}
                  scrubberEnd={scrubberEnd}
                  playing={playing}
                  onTogglePlay={() => {
                    if (scrubberEnd >= data.series.length) setScrubberEnd(2);
                    setPlaying((p) => !p);
                  }}
                  onChangeEnd={(idx) => {
                    setPlaying(false);
                    setScrubberEnd(idx);
                  }}
                  onReset={() => {
                    setPlaying(false);
                    setScrubberEnd(data.series.length);
                  }}
                />

                <KpiGrid lang={lang} kpis={data.kpis} />

                <section className="pb-4">
                  <ModularGrid
                    layout={analyticsLayout}
                    editing={layoutEditing}
                    rowHeight={24}
                    gap={14}
                    onChange={(next) => handleLayoutLiveChange('analytics', next)}
                    onCommit={(next) => handleLayoutCommit('analytics', next)}
                    items={[
                      {
                        id: 'trend',
                        title: t.modules.trend,
                        render: () => (
                          <MainTrendChart
                            lang={lang}
                            series={visibleSeries}
                            repos={data.repos}
                            height="100%"
                            onChartReady={(inst) => {
                              mainChartRef.current = inst;
                            }}
                          />
                        ),
                      },
                      {
                        id: 'donut',
                        title: t.modules.donut,
                        render: () => <RepoDonutCard lang={lang} repos={data.repos} compact />,
                      },
                      {
                        id: 'votby',
                        title: t.modules.votby,
                        render: () => (
                          <VotbyCard
                            lang={lang}
                            summary={data.votby_summary}
                            ideas={data.votby_ideas}
                            source={data.sources.votby}
                            checking={manualRefreshing}
                            compact
                            onCheckNow={() => void triggerManualRefresh('votby')}
                            onOpenSettings={() => {
                              setSettingsTab('votby');
                              setSettingsOpen(true);
                            }}
                          />
                        ),
                      },
                      {
                        id: 'releases',
                        title: t.modules.releases,
                        render: () => (
                          <ReleasesCard
                            lang={lang}
                            repos={data.repos}
                            referrers={data.top_referrers}
                          />
                        ),
                      },
                      {
                        id: 'threads',
                        title: t.modules.threads,
                        render: () => (
                          <ThreadsCard
                            lang={lang}
                            handle={data.threads_profile.handle}
                            followers={data.threads_profile.followers}
                            connectionMode={data.threads_profile.connection_mode}
                            posts={data.threads_posts}
                            bestHours={data.best_hours}
                            onOpenThreadsSettings={() => {
                              setSettingsTab('threads');
                              setSettingsOpen(true);
                            }}
                          />
                        ),
                      },
                      {
                        id: 'donations',
                        title: t.modules.donations,
                        render: () => (
                          <DonationsCard
                            lang={lang}
                            donations={data.donations}
                            fundraise={data.fundraise}
                            checking={manualRefreshing}
                            onCheckNow={() => void triggerManualRefresh('yoomoney')}
                          />
                        ),
                      },
                      {
                        id: 'autoposter',
                        title: t.modules.autoposter,
                        render: () => (
                          <AutoposterCard
                            lang={lang}
                            autoposter={data.autoposter}
                            source={data.sources.autoposter}
                            checking={manualRefreshing}
                            onCheckNow={() => void triggerManualRefresh('autoposter')}
                            onOpenSettings={() => {
                              setSettingsTab('autoposter');
                              setSettingsOpen(true);
                            }}
                          />
                        ),
                      },
                    ]}
                  />
                </section>
              </>
            )}
          </>
        ) : (
          <div className="flex-1 flex items-center justify-center text-sm text-[#96A6BD]">
            PulseHUD…
          </div>
        )}
      </main>

      <SettingsDialog
        open={settingsOpen}
        initialTab={settingsTab}
        lang={lang}
        appVersion={data?.app_version}
        config={config}
        monitors={monitors}
        onOpenChange={setSettingsOpen}
        onSaveConfig={saveConfig}
      />
    </div>
  );
}

export default App;
