import { useMemo } from 'react';
import { EChart } from './EChart';
import { COPY, formatNum } from '../lib/i18n';
import type { DashboardResponse, KpiMetric, Lang } from '../types';

interface KpiGridProps {
  lang: Lang;
  kpis: DashboardResponse['kpis'];
  compact?: boolean;
}

interface CardSpec {
  key: keyof DashboardResponse['kpis'];
  label: string;
  color: string;
  metric: KpiMetric;
  suffix?: string;
  isDecimal?: boolean;
}

function buildSparkOption(values: number[], color: string) {
  const safe = values.length >= 2 ? values : [0, ...(values.length ? values : [0])];
  const lastIdx = safe.length - 1;
  const minVal = Math.min(...safe);
  const maxVal = Math.max(...safe);
  const isFlat = maxVal === minVal;
  return {
    animationDuration: 360,
    grid: { left: 4, right: 6, top: 8, bottom: 4 },
    xAxis: { type: 'category', show: false, boundaryGap: false, data: safe.map((_, i) => i) },
    yAxis: {
      type: 'value',
      show: false,
      min: isFlat ? maxVal : 0,
      max: isFlat ? maxVal + 1 : Math.max(1, maxVal * 1.12),
    },
    series: [
      {
        type: 'line',
        data: safe,
        smooth: 0.35,
        symbol: 'circle',
        symbolSize: (_val: unknown, params: { dataIndex: number }) => (params.dataIndex === lastIdx ? 6 : 0),
        showAllSymbol: true,
        lineStyle: { width: 2, color },
        itemStyle: { color, borderColor: '#ffffff', borderWidth: 1.5 },
        areaStyle: {
          color: {
            type: 'linear',
            x: 0,
            y: 0,
            x2: 0,
            y2: 1,
            colorStops: [
              { offset: 0, color: `${color}48` },
              { offset: 1, color: `${color}00` },
            ],
          },
        },
      },
    ],
  };
}

export function KpiGrid({ lang, kpis, compact = false }: KpiGridProps) {
  const t = COPY[lang];

  const cards: CardSpec[] = useMemo(
    () => [
      { key: 'downloads', label: t.kpi.downloads, color: '#5EEAD4', metric: kpis.downloads },
      { key: 'github_views', label: t.kpi.githubViews, color: '#38BDF8', metric: kpis.github_views },
      { key: 'stars', label: t.kpi.stars, color: '#F6AD55', metric: kpis.stars },
      { key: 'threads_views', label: t.kpi.threadsViews, color: '#A78BFA', metric: kpis.threads_views },
      {
        key: 'threads_eng',
        label: t.kpi.threadsEng,
        color: '#5EEAD4',
        metric: kpis.threads_eng,
        suffix: '%',
        isDecimal: true,
      },
      {
        key: 'yoomoney',
        label: t.kpi.yoomoney,
        color: '#34D399',
        metric: kpis.yoomoney,
        suffix: ' ₽',
      },
    ],
    [kpis, t],
  );

  return (
    <section className="grid grid-cols-2 md:grid-cols-3 xl:grid-cols-6 gap-3">
      {cards.map((card) => {
        const delta = card.metric.delta_pct;
        const hasPositive = delta !== null && delta >= 0;
        const formattedValue = card.isDecimal
          ? `${card.metric.value.toFixed(2).replace('.', lang === 'ru' ? ',' : '.')}${card.suffix ?? ''}`
          : `${formatNum(card.metric.value, lang)}${card.suffix ?? ''}`;

        return (
          <div
            key={card.key}
            className={`ph-card t-panel-reveal flex flex-col justify-between ${
              compact ? 'p-3 rounded-2xl' : 'p-4'
            }`}
          >
            <div>
              <div className="text-[12px] font-medium text-[#B4C2D6] whitespace-nowrap truncate">
                {card.label}
              </div>

              <div
                key={`${card.key}-${formattedValue}`}
                className={`t-number-pop ph-tabular font-bold tracking-tight text-white mt-1.5 ${
                  compact ? 'text-2xl' : 'text-[26px]'
                }`}
              >
                {formattedValue}
              </div>

              <div className="mt-1.5 flex items-center gap-1.5 min-h-[22px]">
                {delta !== null && (
                  <span
                    className={`ph-tabular text-[11px] font-semibold px-2 py-0.5 rounded-full whitespace-nowrap ${
                      hasPositive
                        ? 'bg-emerald-400/15 text-emerald-300'
                        : 'bg-rose-400/15 text-rose-300'
                    }`}
                  >
                    {hasPositive ? '▲' : '▼'} {Math.abs(delta).toFixed(1)}%
                  </span>
                )}
                <span className="text-[11px] text-[#96A6BD] truncate whitespace-nowrap">
                  {card.metric.secondary}
                </span>
              </div>
            </div>

            <div className={compact ? 'h-9 mt-1.5' : 'h-12 mt-2.5'}>
              <EChart option={buildSparkOption(card.metric.sparkline, card.color)} />
            </div>
          </div>
        );
      })}
    </section>
  );
}
