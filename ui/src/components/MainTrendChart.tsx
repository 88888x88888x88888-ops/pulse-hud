import { useMemo, useState } from 'react';
import type * as echartsType from 'echarts/core';
import { EChart } from './EChart';
import { computeMedian, computeRollingAverage } from '../lib/analytics';
import { COPY, formatNum } from '../lib/i18n';
import type { DailyPoint, Lang } from '../types';

interface MainTrendChartProps {
  lang: Lang;
  series: DailyPoint[];
  height?: number | string;
  onChartReady?: (instance: echartsType.ECharts | null) => void;
}

type ChartMode = 'all' | 'github' | 'threads';

const SHORT_REPO_NAMES: Record<string, string> = {
  'dlna-plus-mini-server': 'DLNA+',
  'multi-monitor-tray-dimmer': 'Dimmer',
  'dnevnik-ii': 'Dnevnik',
  pinshot: 'PinShot',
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
  height = 290,
  onChartReady,
}: MainTrendChartProps) {
  const t = COPY[lang];
  const [mode, setMode] = useState<ChartMode>('all');

  const option = useMemo(() => {
    const dates = series.map((d) => d.date.slice(5));
    const hasGhViews = series.some((d) => d.github_views > 0);
    const dlVals = series.map((d) => d.github_downloads);
    const ghViewVals = series.map((d) => d.github_views);
    const threadsVals = series.map((d) => d.threads_views);

    const showGithub = mode === 'all' || mode === 'github';
    const showThreads = mode === 'all' || mode === 'threads';

    const avgBase = showGithub
      ? hasGhViews && mode === 'github'
        ? ghViewVals
        : dlVals
      : threadsVals;
    const avg7 = computeRollingAverage(avgBase, 7);
    const medianVal = Math.round(computeMedian(avgBase));

    const maxDl = Math.max(0, ...dlVals);
    const maxThreads = Math.max(0, ...threadsVals);

    let ghPeakIdx = 0;
    let ghPeakVal = 0;
    dlVals.forEach((v, i) => {
      if (v > ghPeakVal) {
        ghPeakVal = v;
        ghPeakIdx = i;
      }
    });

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
            const showLabel = idx - lastLabelIdx >= 3;
            if (showLabel) lastLabelIdx = idx;
            return {
              xAxis: idx,
              label: {
                show: showLabel,
                formatter: formatReleaseBadge(d.release_events),
                color: '#5EEAD4',
                fontSize: 10,
                backgroundColor: 'rgba(12, 19, 32, 0.90)',
                padding: [2, 6],
                borderRadius: 6,
              },
              lineStyle: { color: 'rgba(94, 234, 212, 0.30)', type: 'dashed' as const },
            };
          })
          .filter(Boolean)
      : [];

    const activeSeries: Record<string, unknown>[] = [];

    if (showGithub) {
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
        markPoint:
          ghPeakVal > 0
            ? {
                symbol: 'pin',
                symbolSize: 28,
                itemStyle: { color: '#5EEAD4' },
                label: {
                  show: true,
                  position: 'top',
                  distance: 4,
                  color: '#5EEAD4',
                  fontSize: 10,
                  fontWeight: 600,
                  formatter: () => `${t.charts.peakPrefix} ${formatNum(ghPeakVal, lang)}`,
                },
                data: [{ coord: [ghPeakIdx, ghPeakVal] }],
              }
            : undefined,
        markLine:
          releaseMarkers.length > 0 || medianVal > 0
            ? {
                silent: true,
                symbol: ['none', 'none'],
                data: [
                  ...(medianVal > 0
                    ? [
                        {
                          yAxis: medianVal,
                          lineStyle: { color: 'rgba(94,234,212,0.22)', type: 'dashed' as const },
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

      if (hasGhViews) {
        activeSeries.push({
          name: t.charts.seriesGhViews,
          type: 'line',
          yAxisIndex: 0,
          smooth: 0.35,
          symbol: 'none',
          data: ghViewVals,
          lineStyle: { width: 2, type: 'dashed', color: '#38BDF8' },
          itemStyle: { color: '#38BDF8' },
        });
      }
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
        lineStyle: { width: 2.4, color: '#F6AD55' },
        itemStyle: { color: '#F6AD55' },
        areaStyle: {
          color: {
            type: 'linear',
            x: 0,
            y: 0,
            x2: 0,
            y2: 1,
            colorStops: [
              { offset: 0, color: 'rgba(246, 173, 85, 0.24)' },
              { offset: 1, color: 'rgba(246, 173, 85, 0.01)' },
            ],
          },
        },
        markPoint:
          !showGithub && thPeakVal > 0
            ? {
                symbol: 'circle',
                symbolSize: 8,
                itemStyle: { color: '#ffffff', borderColor: '#F6AD55', borderWidth: 2 },
                label: {
                  show: true,
                  position: 'top',
                  distance: 6,
                  color: '#F6AD55',
                  fontSize: 11,
                  fontWeight: 600,
                  formatter: () => `${t.charts.peakPrefix} ${formatNum(thPeakVal, lang)}`,
                },
                data: [{ coord: [thPeakIdx, thPeakVal] }],
              }
            : undefined,
      });
    }

    if (avg7.some((v) => v > 0)) {
      activeSeries.push({
        name: t.charts.seriesAvg7,
        type: 'line',
        yAxisIndex: showGithub ? 0 : 0,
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
        nameTextStyle: { color: '#5EEAD4', fontSize: 10, align: 'left' },
        min: 0,
        max: maxDl > 0 || hasGhViews ? undefined : 10,
        splitLine: { lineStyle: { color: 'rgba(255,255,255,0.06)' } },
        axisLabel: { color: '#5EEAD4', fontSize: 11 },
      });
    }
    if (showThreads) {
      yAxis.push({
        type: 'value',
        name: 'Threads',
        nameTextStyle: { color: '#F6AD55', fontSize: 10, align: showGithub ? 'right' : 'left' },
        min: 0,
        max: maxThreads > 0 ? undefined : 10,
        splitLine: { show: !showGithub, lineStyle: { color: 'rgba(255,255,255,0.06)' } },
        axisLabel: { color: '#F6AD55', fontSize: 11 },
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
            lines.push(
              `<div><span style="color:#5EEAD4">●</span> ${escapeHtml(t.charts.seriesDownloads)}: <b>${escapeHtml(formatNum(pt.github_downloads, lang))}</b></div>`,
            );
            if (pt.github_views > 0) {
              lines.push(
                `<div><span style="color:#38BDF8">●</span> ${escapeHtml(t.charts.seriesGhViews)}: <b>${escapeHtml(formatNum(pt.github_views, lang))}</b></div>`,
              );
            }
          }
          if (showThreads) {
            lines.push(
              `<div><span style="color:#F6AD55">●</span> ${escapeHtml(t.charts.seriesThreads)}: <b>${escapeHtml(formatNum(pt.threads_views, lang))}</b>${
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
              lines.push(
                `<div style="color:#5EEAD4;font-size:11px">• ${escapeHtml(ev)}</div>`,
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
  }, [lang, mode, series, t]);

  const fillHeight = height === '100%';

  return (
    <div className="ph-card p-4 sm:p-5 flex flex-col justify-between h-full min-h-0">
      <div className="flex flex-wrap items-start justify-between gap-3 mb-2 shrink-0">
        <div>
          <h2 className="text-base font-semibold text-white">{t.charts.mainTitle}</h2>
          <p className="text-xs text-[#96A6BD] mt-0.5">{t.charts.mainSub}</p>
        </div>

        <div className="flex flex-wrap items-center gap-3">
          <div className="ph-pill-track">
            {(['all', 'github', 'threads'] as const).map((m) => (
              <button
                key={m}
                type="button"
                data-active={mode === m}
                onClick={() => setMode(m)}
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

          <div className="flex items-center gap-3 text-xs text-[#D6DFEC]">
            {(mode === 'all' || mode === 'github') && (
              <span className="inline-flex items-center gap-1.5 whitespace-nowrap">
                <span className="w-2 h-2 rounded-full bg-[#5EEAD4]" />
                GitHub
              </span>
            )}
            {(mode === 'all' || mode === 'threads') && (
              <span className="inline-flex items-center gap-1.5 whitespace-nowrap">
                <span className="w-2 h-2 rounded-full bg-[#F6AD55]" />
                Threads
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
