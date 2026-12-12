import { useMemo, useState } from 'react';
import type * as echartsType from 'echarts/core';
import { EChart } from './EChart';
import { computeMedian, computeRollingAverage } from '../lib/analytics';
import { THREADS_COLOR, buildRepoColorMap, hexToRgba } from '../lib/colors';
import { COPY, formatNum } from '../lib/i18n';
import type { DailyPoint, Lang, RepoSummary } from '../types';

interface MainTrendChartProps {
  lang: Lang;
  series: DailyPoint[];
  repos?: RepoSummary[];
  height?: number | string;
  onChartReady?: (instance: echartsType.ECharts | null) => void;
}

type ChartMode = 'all' | 'github' | 'threads';

const CHART_MODE_STORAGE_KEY = 'pulsehud_chart_mode_v1';

function readChartMode(): ChartMode {
  try {
    const raw = localStorage.getItem(CHART_MODE_STORAGE_KEY);
    if (raw === 'github' || raw === 'threads' || raw === 'all') return raw;
  } catch {
    // ignore storage errors
  }
  return 'all';
}

const SHORT_REPO_NAMES: Record<string, string> = {
  'dlna-plus-mini-server': 'DLNA+',
  'multi-monitor-tray-dimmer': 'Dimmer',
  'dnevnik-ii': 'Dnevnik',
  pinshot: 'PinShot',
  'chto-pozhrat': 'Что пожрать',
  'apps-catalog': 'Catalog',
  'pulse-hud': 'PulseHUD',
};

function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function shortRepoLabel(repo: string): string {
  const key = repo.toLowerCase();
  if (SHORT_REPO_NAMES[key]) return SHORT_REPO_NAMES[key];
  return repo.length > 11 ? `${repo.slice(0, 10)}…` : repo;
}

function extractRepoNameFromEvent(eventStr: string): string {
  return (eventStr.split(/\s+/)[0] || '').trim();
}

function formatReleaseBadge(events: string[]): string {
  if (events.length === 0) return '';
  const first = events[0];
  const parts = first.split(/\s+/);
  const repo = shortRepoLabel(parts[0] || '');
  const tag = parts[1] || '';
  const suffix = events.length > 1 ? ` +${events.length - 1}` : '';
  return `${repo} ${tag}${suffix}`.trim();
}

export function MainTrendChart({
  lang,
  series,
  repos = [],
  height = 290,
  onChartReady,
}: MainTrendChartProps) {
  const t = COPY[lang];
  const [mode, setMode] = useState<ChartMode>(() => readChartMode());
  const [focusedRepo, setFocusedRepo] = useState<string | null>(null);

  const handleChangeMode = (next: ChartMode) => {
    setMode(next);
    try {
      localStorage.setItem(CHART_MODE_STORAGE_KEY, next);
    } catch {
      // ignore storage errors
    }
  };

  const { orderedRepos, colorByRepo } = useMemo(() => buildRepoColorMap(repos), [repos]);

  const chartRepos = useMemo(() => {
    const withSeriesActivity = orderedRepos.filter((r) =>
      series.some((d) => (d.repo_downloads?.[r.name] ?? 0) > 0),
    );
    const base = withSeriesActivity.length > 0 ? withSeriesActivity : orderedRepos;
    return base;
  }, [orderedRepos, series]);

  const activeFocusedRepo =
    focusedRepo && chartRepos.some((r) => r.name === focusedRepo) ? focusedRepo : null;

  const visibleRepos = useMemo(
    () => (activeFocusedRepo ? chartRepos.filter((r) => r.name === activeFocusedRepo) : chartRepos),
    [activeFocusedRepo, chartRepos],
  );

  const option = useMemo(() => {
    const dates = series.map((d) => d.date.slice(5));
    const hasGhViews = series.some((d) => d.github_views > 0);
    const dlVals = series.map((d) => d.github_downloads);
    const ghViewVals = series.map((d) => d.github_views);
    const threadsVals = series.map((d) => d.threads_views);

    const showGithub = mode === 'all' || mode === 'github';
    const showThreads = mode === 'all' || mode === 'threads';

    const singleRepoVals =
      visibleRepos.length === 1
        ? series.map((d) => d.repo_downloads?.[visibleRepos[0].name] ?? d.github_downloads)
        : dlVals;

    const avgBase = showGithub
      ? hasGhViews && mode === 'github'
        ? ghViewVals
        : singleRepoVals
      : threadsVals;
    const avg7 = computeRollingAverage(avgBase, 7);
    const medianVal = Math.round(computeMedian(avgBase));

    const maxRepoVal =
      visibleRepos.length > 0
        ? Math.max(
            0,
            ...visibleRepos.flatMap((r) => series.map((d) => d.repo_downloads?.[r.name] ?? 0)),
          )
        : Math.max(0, ...dlVals);
    const maxThreads = Math.max(0, ...threadsVals);

    let thPeakIdx = 0;
    let thPeakVal = 0;
    threadsVals.forEach((v, i) => {
      if (v > thPeakVal) {
        thPeakVal = v;
        thPeakIdx = i;
      }
    });

    let lastLabelIdx = -999;
    const releaseMarkers = showGithub
      ? series
          .map((d, idx) => {
            if (d.release_events.length === 0) return null;
            const firstRepo = extractRepoNameFromEvent(d.release_events[0]);
            if (activeFocusedRepo && !d.release_events.some((ev) => extractRepoNameFromEvent(ev) === activeFocusedRepo)) {
              return null;
            }
            const badgeColor = colorByRepo[firstRepo] ?? '#5EEAD4';
            const showLabel = idx - lastLabelIdx >= 3;
            if (showLabel) lastLabelIdx = idx;
            return {
              xAxis: idx,
              label: {
                show: showLabel,
                formatter: formatReleaseBadge(d.release_events),
                color: badgeColor,
                fontSize: 10,
                backgroundColor: 'rgba(12, 19, 32, 0.90)',
                padding: [2, 6],
                borderRadius: 6,
              },
              lineStyle: { color: hexToRgba(badgeColor, 0.34), type: 'dashed' as const },
            };
          })
          .filter(Boolean)
      : [];

    const activeSeries: Record<string, unknown>[] = [];

    if (showGithub && visibleRepos.length > 0) {
      visibleRepos.forEach((repo, idx) => {
        const c = colorByRepo[repo.name] ?? '#5EEAD4';
        const shortName = shortRepoLabel(repo.name);
        const repoVals = series.map((d) => d.repo_downloads?.[repo.name] ?? 0);

        let repoPeakIdx = 0;
        let repoPeakVal = 0;
        repoVals.forEach((v, i) => {
          if (v > repoPeakVal) {
            repoPeakVal = v;
            repoPeakIdx = i;
          }
        });

        activeSeries.push({
          name: `${shortName} (${t.charts.seriesDownloads})`,
          type: 'bar',
          yAxisIndex: 0,
          barMaxWidth: visibleRepos.length === 1 ? 16 : 12,
          barGap: '16%',
          barCategoryGap: '26%',
          data: repoVals.map((v) => (v > 0 ? v : null)),
          itemStyle: {
            borderRadius: [5, 5, 0, 0],
            color: {
              type: 'linear',
              x: 0,
              y: 0,
              x2: 0,
              y2: 1,
              colorStops: [
                { offset: 0, color: c },
                { offset: 1, color: hexToRgba(c, 0.25) },
              ],
            },
          },
          markPoint:
            visibleRepos.length === 1 && repoPeakVal > 0
              ? {
                  symbol: 'pin',
                  symbolSize: 28,
                  itemStyle: { color: c },
                  label: {
                    show: true,
                    position: 'top',
                    distance: 4,
                    color: c,
                    fontSize: 10,
                    fontWeight: 600,
                    formatter: () => `${t.charts.peakPrefix} ${formatNum(repoPeakVal, lang)}`,
                  },
                  data: [{ coord: [repoPeakIdx, repoPeakVal] }],
                }
              : undefined,
          markLine:
            idx === 0 && (releaseMarkers.length > 0 || (visibleRepos.length === 1 && medianVal > 0))
              ? {
                  silent: true,
                  symbol: ['none', 'none'],
                  data: [
                    ...(visibleRepos.length === 1 && medianVal > 0
                      ? [
                          {
                            yAxis: medianVal,
                            lineStyle: { color: hexToRgba(c, 0.25), type: 'dashed' as const },
                            label: {
                              show: true,
                              position: 'insideEndTop',
                              formatter: `${t.charts.seriesBaseline}: ${formatNum(medianVal, lang)}`,
                              color: '#96A6BD',
                              fontSize: 10,
                            },
                          },
                        ]
                      : []),
                    ...releaseMarkers,
                  ],
                }
              : undefined,
        });

        activeSeries.push({
          name: shortName,
          type: 'line',
          yAxisIndex: 0,
          smooth: 0.35,
          symbol: 'circle',
          symbolSize: 4,
          showSymbol: false,
          data: repoVals,
          lineStyle: { width: 2, color: c },
          itemStyle: { color: c },
        });
      });

      if (hasGhViews) {
        activeSeries.push({
          name: t.charts.seriesGhViews,
          type: 'line',
          yAxisIndex: 0,
          smooth: 0.35,
          symbol: 'none',
          data: ghViewVals,
          lineStyle: { width: 1.5, type: 'dashed', color: 'rgba(148, 163, 184, 0.55)' },
          itemStyle: { color: '#94A3B8' },
        });
      }
    } else if (showGithub) {
      activeSeries.push({
        name: t.charts.seriesDownloads,
        type: 'bar',
        yAxisIndex: 0,
        barMaxWidth: 16,
        data: dlVals,
        itemStyle: {
          borderRadius: [6, 6, 0, 0],
          color: {
            type: 'linear',
            x: 0,
            y: 0,
            x2: 0,
            y2: 1,
            colorStops: [
              { offset: 0, color: '#5EEAD4' },
              { offset: 1, color: 'rgba(94, 234, 212, 0.25)' },
            ],
          },
        },
        markLine:
          releaseMarkers.length > 0
            ? { silent: true, symbol: ['none', 'none'], data: releaseMarkers }
            : undefined,
      });
    }

    if (showThreads) {
      activeSeries.push({
        name: t.charts.seriesThreads,
        type: 'line',
        yAxisIndex: showGithub ? 1 : 0,
        smooth: 0.38,
        data: threadsVals,
        symbol: 'circle',
        symbolSize: 5,
        showSymbol: false,
        lineStyle: { width: 2.3, color: THREADS_COLOR },
        itemStyle: { color: THREADS_COLOR },
        areaStyle: {
          color: {
            type: 'linear',
            x: 0,
            y: 0,
            x2: 0,
            y2: 1,
            colorStops: [
              { offset: 0, color: hexToRgba(THREADS_COLOR, 0.22) },
              { offset: 1, color: hexToRgba(THREADS_COLOR, 0.01) },
            ],
          },
        },
        markPoint:
          !showGithub && thPeakVal > 0
            ? {
                symbol: 'circle',
                symbolSize: 8,
                itemStyle: { color: '#ffffff', borderColor: THREADS_COLOR, borderWidth: 2 },
                label: {
                  show: true,
                  position: 'top',
                  distance: 6,
                  color: THREADS_COLOR,
                  fontSize: 11,
                  fontWeight: 600,
                  formatter: () => `${t.charts.peakPrefix} ${formatNum(thPeakVal, lang)}`,
                },
                data: [{ coord: [thPeakIdx, thPeakVal] }],
              }
            : undefined,
      });
    }

    if ((!showGithub || visibleRepos.length <= 1) && avg7.some((v) => v > 0)) {
      activeSeries.push({
        name: t.charts.seriesAvg7,
        type: 'line',
        yAxisIndex: 0,
        smooth: 0.38,
        data: avg7,
        symbol: 'none',
        lineStyle: { width: 1.5, type: 'dotted', color: '#38BDF8' },
        itemStyle: { color: '#38BDF8' },
      });
    }

    const yAxis: Record<string, unknown>[] = [];
    if (showGithub) {
      yAxis.push({
        type: 'value',
        name: 'GitHub',
        nameTextStyle: { color: '#B4C2D6', fontSize: 10, align: 'left' },
        min: 0,
        max: maxRepoVal > 0 || hasGhViews ? undefined : 10,
        splitLine: { lineStyle: { color: 'rgba(255,255,255,0.06)' } },
        axisLabel: { color: '#B4C2D6', fontSize: 11 },
      });
    }
    if (showThreads) {
      yAxis.push({
        type: 'value',
        name: 'Threads',
        nameTextStyle: { color: THREADS_COLOR, fontSize: 10, align: showGithub ? 'right' : 'left' },
        min: 0,
        max: maxThreads > 0 ? undefined : 10,
        splitLine: { show: !showGithub, lineStyle: { color: 'rgba(255,255,255,0.06)' } },
        axisLabel: { color: THREADS_COLOR, fontSize: 11 },
      });
    }

    return {
      animationDuration: 400,
      grid: {
        left: 44,
        right: showGithub && showThreads ? 48 : 20,
        top: 38,
        bottom: 26,
      },
      tooltip: {
        trigger: 'axis',
        backgroundColor: 'rgba(10, 17, 30, 0.96)',
        borderColor: 'rgba(255, 255, 255, 0.16)',
        textStyle: { color: '#F4F7FB', fontSize: 12 },
        axisPointer: {
          type: 'shadow',
          shadowStyle: { color: 'rgba(255, 255, 255, 0.04)' },
        },
        formatter: (params: Array<{ dataIndex: number }>) => {
          const idx = params?.[0]?.dataIndex ?? 0;
          const pt = series[idx];
          if (!pt) return '';
          const lines: string[] = [
            `<div style="font-weight:600;margin-bottom:6px;color:#fff">${escapeHtml(pt.date)}</div>`,
          ];
          if (showGithub) {
            if (visibleRepos.length > 0) {
              let shownRepoRows = 0;
              visibleRepos.forEach((repo) => {
                const val = pt.repo_downloads?.[repo.name] ?? 0;
                if (val > 0 || visibleRepos.length === 1) {
                  const col = colorByRepo[repo.name] ?? '#5EEAD4';
                  lines.push(
                    `<div><span style="color:${col}">●</span> ${escapeHtml(repo.name)}: <b>${escapeHtml(formatNum(val, lang))}</b></div>`,
                  );
                  shownRepoRows += 1;
                }
              });
              if (shownRepoRows === 0) {
                lines.push(
                  `<div><span style="color:#5EEAD4">●</span> ${escapeHtml(t.charts.seriesDownloads)}: <b>${escapeHtml(formatNum(pt.github_downloads, lang))}</b></div>`,
                );
              } else if (visibleRepos.length > 1 && pt.github_downloads > 0) {
                lines.push(
                  `<div style="color:#B4C2D6;font-size:11px;margin-top:2px">${escapeHtml(t.charts.seriesDownloads)}: <b>${escapeHtml(formatNum(pt.github_downloads, lang))}</b></div>`,
                );
              }
            } else {
              lines.push(
                `<div><span style="color:#5EEAD4">●</span> ${escapeHtml(t.charts.seriesDownloads)}: <b>${escapeHtml(formatNum(pt.github_downloads, lang))}</b></div>`,
              );
            }
            if (pt.github_views > 0) {
              lines.push(
                `<div><span style="color:#94A3B8">●</span> ${escapeHtml(t.charts.seriesGhViews)}: <b>${escapeHtml(formatNum(pt.github_views, lang))}</b></div>`,
              );
            }
          }
          if (showThreads) {
            lines.push(
              `<div><span style="color:${THREADS_COLOR}">●</span> ${escapeHtml(t.charts.seriesThreads)}: <b>${escapeHtml(formatNum(pt.threads_views, lang))}</b>${
                pt.threads_posts > 0
                  ? ` <span style="color:#96A6BD">(${escapeHtml(t.charts.tooltipPosts)}: ${pt.threads_posts})</span>`
                  : ''
              }</div>`,
            );
          }
          if (showGithub && pt.release_events.length > 0) {
            lines.push(
              `<div style="margin-top:6px;padding-top:6px;border-top:1px solid rgba(255,255,255,0.12);color:#B4C2D6;font-size:11px">${escapeHtml(t.charts.tooltipReleases)}:</div>`,
            );
            pt.release_events.forEach((ev) => {
              const evRepo = extractRepoNameFromEvent(ev);
              const evCol = colorByRepo[evRepo] ?? '#5EEAD4';
              lines.push(
                `<div style="color:${evCol};font-size:11px">• ${escapeHtml(ev)}</div>`,
              );
            });
          }
          return lines.join('');
        },
      },
      xAxis: {
        type: 'category',
        data: dates,
        axisLine: { lineStyle: { color: 'rgba(255,255,255,0.08)' } },
        axisTick: { show: false },
        axisLabel: { color: '#96A6BD', fontSize: 11 },
      },
      yAxis,
      series: activeSeries,
    };
  }, [lang, mode, series, t, visibleRepos, colorByRepo, activeFocusedRepo]);

  const fillHeight = height === '100%';

  return (
    <div className="ph-card p-4 sm:p-5 flex flex-col justify-between h-full min-h-0">
      <div className="flex flex-wrap items-start justify-between gap-2.5 mb-2 shrink-0">
        <div>
          <h2 className="text-base font-semibold text-white">{t.charts.mainTitle}</h2>
          <p className="text-xs text-[#96A6BD] mt-0.5">{t.charts.mainSub}</p>
        </div>

        <div className="flex flex-wrap items-center gap-2.5">
          <div className="ph-pill-track">
            {(['all', 'github', 'threads'] as const).map((m) => (
              <button
                key={m}
                type="button"
                data-active={mode === m}
                onClick={() => handleChangeMode(m)}
                className="ph-pill-btn"
              >
                {m === 'all'
                  ? t.charts.modeAll
                  : m === 'github'
                    ? t.charts.modeGithub
                    : t.charts.modeThreads}
              </button>
            ))}
          </div>

          <div className="flex flex-wrap items-center gap-1.5 text-[11px] text-[#D6DFEC]">
            {(mode === 'all' || mode === 'github') &&
              (chartRepos.length > 0 ? (
                chartRepos.map((r) => {
                  const col = colorByRepo[r.name] ?? '#5EEAD4';
                  const isFocused = activeFocusedRepo === r.name;
                  const isDimmed = Boolean(activeFocusedRepo && !isFocused);
                  return (
                    <button
                      key={r.name}
                      type="button"
                      onClick={() =>
                        setFocusedRepo((prev) => (prev === r.name ? null : r.name))
                      }
                      title={r.name}
                      className={`inline-flex items-center gap-1 px-2 py-0.5 rounded-full border transition-colors whitespace-nowrap cursor-pointer ${
                        isFocused
                          ? 'bg-white/12 border-white/25 text-white'
                          : 'bg-white/[0.03] hover:bg-white/[0.08] border-white/10 text-[#D6DFEC]'
                      } ${isDimmed ? 'opacity-45' : ''}`}
                    >
                      <span
                        className="w-2 h-2 rounded-full shrink-0"
                        style={{ backgroundColor: col }}
                      />
                      <span>{shortRepoLabel(r.name)}</span>
                    </button>
                  );
                })
              ) : (
                <span className="inline-flex items-center gap-1.5 whitespace-nowrap px-1">
                  <span className="w-2 h-2 rounded-full bg-[#5EEAD4]" />
                  GitHub
                </span>
              ))}
            {(mode === 'all' || mode === 'threads') && (
              <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full bg-white/[0.03] border border-white/10 whitespace-nowrap">
                <span
                  className="w-2 h-2 rounded-full shrink-0"
                  style={{ backgroundColor: THREADS_COLOR }}
                />
                <span>Threads</span>
              </span>
            )}
          </div>
        </div>
      </div>

      <div
        style={fillHeight ? undefined : { height }}
        className={fillHeight ? 'flex-1 min-h-0 w-full' : 'w-full min-h-[200px]'}
      >
        <EChart option={option} onInstance={onChartReady} />
      </div>
    </div>
  );
}
