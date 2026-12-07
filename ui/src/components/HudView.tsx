import { KpiGrid } from './KpiGrid';
import { MainTrendChart } from './MainTrendChart';
import { RepoDonutCard } from './RepoDonutCard';
import { COPY, formatNum, formatRelativeTime } from '../lib/i18n';
import type { DashboardResponse, DailyPoint, Lang } from '../types';

interface HudViewProps {
  lang: Lang;
  data: DashboardResponse;
  visibleSeries: DailyPoint[];
}

export function HudView({ lang, data, visibleSeries }: HudViewProps) {
  const t = COPY[lang];
  const latestDonation = data.donations[0];
  const latestPost = data.threads_posts[0];
  const topRepo = [...data.repos].sort((a, b) => b.total_downloads - a.total_downloads)[0];

  return (
    <div className="flex-1 min-h-0 flex flex-col gap-3 overflow-hidden">
      <KpiGrid lang={lang} kpis={data.kpis} compact />

      <div className="flex-1 min-h-[210px] grid grid-cols-1 lg:grid-cols-12 gap-3">
        <div className="lg:col-span-8 min-h-0">
          <MainTrendChart lang={lang} series={visibleSeries} height="100%" />
        </div>
        <div className="lg:col-span-4 min-h-0">
          <RepoDonutCard lang={lang} repos={data.repos} compact />
        </div>
      </div>

      {/* Bottom compact live telemetry ticker strip designed for 1280x720 & 1920x1080 2nd screen */}
      <div className="ph-card px-4 py-2.5 rounded-2xl shrink-0 grid grid-cols-1 md:grid-cols-4 gap-3 text-xs">
        <div className="flex items-center justify-between gap-2 min-w-0">
          <span className="text-[#96A6BD] uppercase text-[10px] font-semibold tracking-wider shrink-0">
            GitHub
          </span>
          <span className="ph-tabular text-[#5EEAD4] truncate">
            {topRepo
              ? `${topRepo.name} ${topRepo.latest_tag} · ${formatNum(topRepo.total_downloads, lang)} dl`
              : '—'}
          </span>
        </div>

        <div className="flex items-center justify-between gap-2 min-w-0 md:border-l md:border-white/10 md:pl-3">
          <span className="text-[#96A6BD] uppercase text-[10px] font-semibold tracking-wider shrink-0">
            Threads
          </span>
          <span className="ph-tabular text-[#A78BFA] truncate">
            {latestPost
              ? `${formatNum(latestPost.views, lang)} views · ${latestPost.text.slice(0, 36)}`
              : t.sections.noBestHours}
          </span>
        </div>

        <div className="flex items-center justify-between gap-2 min-w-0 md:border-l md:border-white/10 md:pl-3">
          <span className="text-[#96A6BD] uppercase text-[10px] font-semibold tracking-wider shrink-0">
            ЮMoney
          </span>
          <span className="ph-tabular text-[#34D399] truncate">
            {latestDonation
              ? `+${formatNum(latestDonation.amount, lang)} ₽ (${formatRelativeTime(latestDonation.datetime, lang)})`
              : t.sections.noDonations}
          </span>
        </div>

        <div className="flex items-center justify-between gap-2 min-w-0 md:border-l md:border-white/10 md:pl-3">
          <span className="text-[#96A6BD] uppercase text-[10px] font-semibold tracking-wider shrink-0">
            {lang === 'ru' ? 'Вот бы!' : 'Votby'}
          </span>
          <span className="ph-tabular text-[#FBBF24] truncate">
            {data.votby_summary.published_count > 0
              ? `${formatNum(data.votby_summary.total_views, lang)} views · ${formatNum(data.votby_summary.total_votes, lang)} votes`
              : t.sections.votbyPublishedLabel + ': 0'}
          </span>
        </div>
      </div>
    </div>
  );
}
