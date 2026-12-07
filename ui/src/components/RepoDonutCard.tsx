import { useMemo } from 'react';
import { EChart } from './EChart';
import { COPY, formatNum } from '../lib/i18n';
import type { Lang, RepoSummary } from '../types';

interface RepoDonutCardProps {
  lang: Lang;
  repos: RepoSummary[];
  compact?: boolean;
}

const SLICE_COLORS = ['#5EEAD4', '#F6AD55', '#A78BFA', '#38BDF8', '#34D399', '#FB7185'];

export function RepoDonutCard({ lang, repos, compact = false }: RepoDonutCardProps) {
  const t = COPY[lang];

  const sorted = useMemo(
    () =>
      [...repos]
        .filter((r) => r.total_downloads > 0)
        .sort((a, b) => b.total_downloads - a.total_downloads)
        .slice(0, 5),
    [repos],
  );
  const totalDownloads = useMemo(
    () => sorted.reduce((acc, r) => acc + r.total_downloads, 0),
    [sorted],
  );

  const option = useMemo(() => {
    const data =
      sorted.length > 0 && totalDownloads > 0
        ? sorted.map((r, i) => ({
            name: r.name,
            value: r.total_downloads,
            itemStyle: { color: SLICE_COLORS[i % SLICE_COLORS.length] },
          }))
        : [{ name: 'No downloads', value: 1, itemStyle: { color: 'rgba(255,255,255,0.1)' } }];

    return {
      animationDuration: 400,
      tooltip: {
        trigger: 'item',
        backgroundColor: 'rgba(10, 17, 30, 0.94)',
        borderColor: 'rgba(255, 255, 255, 0.16)',
        textStyle: { color: '#F4F7FB', fontSize: 12 },
      },
      series: [
        {
          type: 'pie',
          radius: compact ? ['68%', '88%'] : ['62%', '84%'],
          center: ['50%', '50%'],
          avoidLabelOverlap: false,
          padAngle: 3,
          itemStyle: {
            borderRadius: 5,
            borderColor: '#0b1220',
            borderWidth: 2,
          },
          label: { show: false },
          data,
        },
      ],
    };
  }, [sorted, totalDownloads, compact]);

  return (
    <div className={`ph-card flex flex-col justify-between h-full min-h-0 overflow-hidden ${compact ? 'p-4' : 'p-5'}`}>
      <div className="flex items-baseline justify-between gap-2 shrink-0">
        <h2 className="text-base font-semibold text-white">{t.charts.donutTitle}</h2>
        <span className="text-xs text-[#96A6BD]">{t.charts.donutSub}</span>
      </div>

      <div className={`relative w-full ${compact ? 'flex-1 min-h-[135px] my-1' : 'h-48 my-2'}`}>
        <EChart option={option} />
        <div className="pointer-events-none absolute inset-0 flex flex-col items-center justify-center px-2 text-center">
          <div className={`ph-tabular font-bold text-white leading-none ${compact ? 'text-lg' : 'text-2xl'}`}>
            {formatNum(totalDownloads, lang)}
          </div>
          <div className={`text-[#96A6BD] mt-1 ${compact ? 'text-[10px]' : 'text-[11px]'}`}>
            {t.charts.donutCenter}
          </div>
        </div>
      </div>

      <div className="flex flex-col gap-1.5 pt-2 border-t border-white/10 max-h-[42%] overflow-y-auto ph-scroll pr-1 shrink-0">
        {sorted.map((r, i) => {
          const share = totalDownloads > 0 ? (r.total_downloads / totalDownloads) * 100 : 0;
          return (
            <div key={r.name} className="flex items-center justify-between gap-2 text-xs">
              <span className="inline-flex items-center gap-2 text-[#D6DFEC] truncate">
                <span
                  className="w-2.5 h-2.5 rounded-full shrink-0"
                  style={{ backgroundColor: SLICE_COLORS[i % SLICE_COLORS.length] }}
                />
                <span className="truncate">{r.name}</span>
              </span>
              <span className="ph-tabular text-[#F4F7FB] whitespace-nowrap">
                {share.toFixed(1)}% · {formatNum(r.total_downloads, lang)}
                {r.latest_tag ? (
                  <span className="text-[#96A6BD] ml-1.5">{r.latest_tag}</span>
                ) : null}
              </span>
            </div>
          );
        })}
      </div>
    </div>
  );
}
