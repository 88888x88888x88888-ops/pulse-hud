import { Flame, Clock, ExternalLink, Repeat, AlertTriangle, TrendingUp } from 'lucide-react';
import { COPY, formatDecimal, formatNum } from '../lib/i18n';
import { postWindowAction } from '../lib/utils';
import type { BestHourSlot, Lang, ThreadsPostItem } from '../types';

interface ThreadsCardProps {
  lang: Lang;
  handle: string;
  followers: number;
  connectionMode: string;
  posts: ThreadsPostItem[];
  bestHours: BestHourSlot[];
  viewsDelta24h?: number | null;
  cooldownWarning?: boolean;
  followersPer1k?: number | null;
  onOpenThreadsSettings: () => void;
}

export function ThreadsCard({
  lang,
  handle,
  followers,
  connectionMode,
  posts,
  bestHours,
  viewsDelta24h,
  cooldownWarning = false,
  followersPer1k,
  onOpenThreadsSettings,
}: ThreadsCardProps) {
  const t = COPY[lang];

  return (
    <div className="ph-card h-full min-h-0 p-5 flex flex-col gap-3.5 overflow-hidden">
      <div className="flex flex-wrap items-start justify-between gap-2 shrink-0">
        <div>
          <h2 className="text-base font-semibold text-white">{t.sections.threadsTitle}</h2>
          <p className="text-xs text-[#96A6BD] mt-0.5">{t.sections.threadsSub}</p>
        </div>

        <div className="flex flex-wrap items-center gap-1.5 shrink-0">
          {viewsDelta24h != null && viewsDelta24h > 0 && (
            <span className="ph-tabular inline-flex items-center gap-1 px-2 py-0.5 rounded-full bg-[#5EEAD4]/15 border border-[#5EEAD4]/35 text-[11px] font-semibold text-[#5EEAD4] whitespace-nowrap">
              <TrendingUp className="w-3 h-3" />
              +{formatNum(viewsDelta24h, lang)} {t.sections.delta24hLabel}
            </span>
          )}
          {followersPer1k != null && followersPer1k > 0 && (
            <span className="ph-tabular inline-flex items-center px-2 py-0.5 rounded-full bg-sky-400/15 border border-sky-400/35 text-[11px] font-semibold text-sky-300 whitespace-nowrap">
              {formatDecimal(followersPer1k, 1, lang)} {t.sections.densityFollLabel}
            </span>
          )}
          <button
            type="button"
            onClick={onOpenThreadsSettings}
            className="px-2.5 py-1 rounded-full bg-white/[0.05] hover:bg-white/[0.1] border border-white/10 text-[11px] text-[#D6DFEC] whitespace-nowrap cursor-pointer"
          >
            {handle ? `@${handle}` : connectionMode}
            {followers > 0 ? ` · ${formatNum(followers, lang)}` : ''}
          </button>
        </div>
      </div>

      {/* Best Posting Hours Callout */}
      <div className="rounded-xl border border-[#A78BFA]/25 bg-[#A78BFA]/10 px-3.5 py-2.5 flex items-start gap-2.5 shrink-0">
        <Clock className="w-4 h-4 text-[#A78BFA] mt-0.5 shrink-0" />
        <div className="text-xs text-[#D6DFEC] leading-relaxed">
          <span className="font-semibold text-white">{t.sections.bestHours} </span>
          {bestHours.length > 0 ? (
            bestHours
              .map(
                (slot) =>
                  `${slot.label} (${formatNum(slot.median_views, lang)} med · ${slot.post_count})`,
              )
              .join(' · ')
          ) : (
            <span className="text-[#B4C2D6]">{t.sections.noBestHours}</span>
          )}
        </div>
      </div>

      {cooldownWarning && (
        <div className="rounded-xl border border-amber-400/35 bg-amber-400/12 px-3 py-2 flex items-center gap-2 text-xs text-amber-200 shrink-0">
          <AlertTriangle className="w-3.5 h-3.5 text-amber-300 shrink-0" />
          <span className="font-medium">{t.sections.cooldownWarning}</span>
        </div>
      )}

      {/* Posts list with breakout / below / repackage / 24h delta badges */}
      <div className="flex-1 min-h-0 overflow-y-auto ph-scroll pr-1 flex flex-col gap-2">
        {posts.length > 0 ? (
          posts.slice(0, 6).map((post) => {
            const badge =
              post.status === 'viral'
                ? {
                    text: t.sections.viral,
                    cls: 'bg-emerald-400/15 text-emerald-300 border-emerald-400/30',
                  }
                : post.status === 'below'
                  ? {
                      text: t.sections.below,
                      cls: 'bg-rose-400/15 text-rose-300 border-rose-400/30',
                    }
                  : {
                      text: t.sections.normal,
                      cls: 'bg-white/8 text-[#B4C2D6] border-white/10',
                    };

            return (
              <div
                key={post.id}
                className="rounded-xl border border-white/10 bg-white/[0.03] px-3.5 py-2.5 flex flex-col gap-1.5"
              >
                <div className="flex items-start justify-between gap-2">
                  <p className="text-xs text-[#F4F7FB] line-clamp-2 leading-relaxed">{post.text}</p>
                  <div className="flex items-center gap-1.5 shrink-0">
                    {post.repackage_candidate && (
                      <span className="inline-flex items-center gap-1 text-[10px] font-semibold px-2 py-0.5 rounded-full border bg-[#A78BFA]/20 text-[#DDD6FE] border-[#A78BFA]/45 whitespace-nowrap">
                        <Repeat className="w-3 h-3" />
                        {t.sections.repackageBadge}
                      </span>
                    )}
                    <span
                      className={`inline-flex items-center gap-1 text-[10px] font-semibold px-2 py-0.5 rounded-full border whitespace-nowrap ${badge.cls}`}
                    >
                      {post.status === 'viral' && <Flame className="w-3 h-3" />}
                      {badge.text}
                    </span>
                  </div>
                </div>

                <div className="flex flex-wrap items-center justify-between gap-2 text-[11px] text-[#96A6BD]">
                  <span className="ph-tabular inline-flex flex-wrap items-center gap-1.5">
                    <span>
                      {formatNum(post.views, lang)} views
                      {post.views_delta_24h != null && post.views_delta_24h > 0 && (
                        <span className="text-[#5EEAD4] font-semibold ml-1 whitespace-nowrap">
                          (+{formatNum(post.views_delta_24h, lang)} 24h)
                        </span>
                      )}
                    </span>
                    <span>· {formatNum(post.likes, lang)} ♥</span>
                    <span>· {formatNum(post.replies, lang)} ↩</span>
                    <span>· {post.eng_rate.toFixed(2)}%</span>
                    {post.eng_per_1k != null && post.eng_per_1k > 0 && (
                      <span className="text-[#B4C2D6]">
                        · {formatDecimal(post.eng_per_1k, 1, lang)} {t.sections.per1kLabel}
                      </span>
                    )}
                  </span>
                  {post.permalink ? (
                    <button
                      type="button"
                      onClick={() =>
                        void postWindowAction('open_url', { url: post.permalink })
                      }
                      className="text-[#A78BFA] hover:underline inline-flex items-center gap-1 whitespace-nowrap cursor-pointer"
                    >
                      <ExternalLink className="w-3 h-3" />
                      Threads
                    </button>
                  ) : null}
                </div>
              </div>
            );
          })
        ) : (
          <div className="rounded-xl border border-dashed border-white/15 px-4 py-6 text-center text-xs text-[#96A6BD]">
            {lang === 'ru'
              ? 'Подключите расширение PulseHUD для Chrome (в настройках → Threads) или укажите Threads API токен — посты и просмотры начнут копиться автоматически.'
              : 'Pair the Chrome Extension (Settings → Threads) or add a Threads API token to start collecting post impressions automatically.'}
          </div>
        )}
      </div>
    </div>
  );
}
