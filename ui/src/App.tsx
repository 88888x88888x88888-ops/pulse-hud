import { useEffect, useMemo, useRef, useState } from 'react';
import type * as echartsType from 'echarts/core';
import { Titlebar } from './components/Titlebar';
import { FilterBar } from './components/FilterBar';
import { TimelineScrubber } from './components/TimelineScrubber';
import { KpiGrid } from './components/KpiGrid';
import { MainTrendChart } from './components/MainTrendChart';
import { RepoDonutCard } from './components/RepoDonutCard';
import { ReleasesCard } from './components/ReleasesCard';
import { ThreadsCard } from './components/ThreadsCard';
import { DonationsCard } from './components/DonationsCard';
import { VotbyCard } from './components/VotbyCard';
import { HudView } from './components/HudView';
import { SettingsDialog } from './components/SettingsDialog';
import { useDashboard } from './hooks/useDashboard';
import { sliceSeriesToIndex } from './lib/analytics';
import { COPY } from './lib/i18n';
import { isEmbeddedWebView, postWindowAction } from './lib/utils';
import type { Lang, Period, ViewMode } from './types';

export function App() {
  const initialQuery = useMemo(() => new URLSearchParams(window.location.search), []);
  const qView = initialQuery.get('view');
  const qLang = initialQuery.get('lang');

  const [period, setPeriod] = useState<Period>('30d');
  const [selectedRepo, setSelectedRepo] = useState<string>('all');
  const [viewMode, setViewMode] = useState<ViewMode>(qView === 'hud' ? 'hud' : 'analytics');
  const [lang, setLang] = useState<Lang>(qLang === 'en' ? 'en' : 'ru');
  const [fullscreen, setFullscreen] = useState(false);
  const [maximized, setMaximized] = useState(false);
  const [alwaysOnTop, setAlwaysOnTop] = useState(false);
  const [activeMonitor, setActiveMonitor] = useState(0);

  const [settingsOpen, setSettingsOpen] = useState(false);
  const [settingsTab, setSettingsTab] = useState<string>('general');

  const [scrubberEnd, setScrubberEnd] = useState<number>(9999);
  const [playing, setPlaying] = useState(false);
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
    if (!config) return;
    if (qLang !== 'ru' && qLang !== 'en') setLang(config.lang);
    if (qView !== 'analytics' && qView !== 'hud') setViewMode(config.default_view);
    setActiveMonitor(config.default_monitor);
    setFullscreen(config.fullscreen_on_start);
    setAlwaysOnTop(config.always_on_top);
  }, [config?.lang, config?.default_view, config?.default_monitor, qLang, qView]);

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

  const handleToggleLang = () => {
    const next: Lang = lang === 'ru' ? 'en' : 'ru';
    setLang(next);
    void saveConfig({ lang: next });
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

  const handleExportPng = () => {
    const chartUrl = mainChartRef.current?.getDataURL({
      type: 'png',
      pixelRatio: 2,
      backgroundColor: '#09101d',
    });
    if (!chartUrl) return;
    const a = document.createElement('a');
    a.href = chartUrl;
    a.download = `pulsehud-${period}-${new Date().toISOString().slice(0, 10)}.png`;
    a.click();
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
              onChangePeriod={setPeriod}
              onChangeRepo={setSelectedRepo}
              onChangeView={setViewMode}
              onExportPng={handleExportPng}
            />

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
              <HudView lang={lang} data={data} visibleSeries={visibleSeries} />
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

                <section className="grid grid-cols-1 lg:grid-cols-12 gap-3.5">
                  <div className="lg:col-span-8 min-w-0">
                    <MainTrendChart
                      lang={lang}
                      series={visibleSeries}
                      height={290}
                      onChartReady={(inst) => {
                        mainChartRef.current = inst;
                      }}
                    />
                  </div>
                  <div className="lg:col-span-4 min-w-0">
                    <RepoDonutCard lang={lang} repos={data.repos} />
                  </div>
                </section>

                <section className="grid grid-cols-1 lg:grid-cols-12 gap-3.5 pb-4">
                  <div className="lg:col-span-5 min-w-0">
                    <ReleasesCard
                      lang={lang}
                      repos={data.repos}
                      referrers={data.top_referrers}
                    />
                  </div>
                  <div className="lg:col-span-4 min-w-0">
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
                  </div>
                  <div className="lg:col-span-3 min-w-0">
                    <DonationsCard
                      lang={lang}
                      donations={data.donations}
                      fundraise={data.fundraise}
                      checking={manualRefreshing}
                      onCheckNow={() => void triggerManualRefresh('yoomoney')}
                    />
                  </div>
                </section>

                <section className="pb-4">
                  <VotbyCard
                    lang={lang}
                    summary={data.votby_summary}
                    ideas={data.votby_ideas}
                    source={data.sources.votby}
                    checking={manualRefreshing}
                    onCheckNow={() => void triggerManualRefresh('votby')}
                    onOpenSettings={() => {
                      setSettingsTab('votby');
                      setSettingsOpen(true);
                    }}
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
