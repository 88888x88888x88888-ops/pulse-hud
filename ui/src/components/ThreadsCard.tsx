import { Flame, Clock, ExternalLink } from 'lucide-react';
import { COPY, formatNum } from '../lib/i18n';
import { postWindowAction } from '../lib/utils';
import type { BestHourSlot, Lang, ThreadsPostItem } from '../types';

interface ThreadsCardProps {
  lang: Lang;
  handle: string;
  followers: number;
  connectionMode: string;
  posts: ThreadsPostItem[];
  bestHours: BestHourSlot[];
  onOpenThreadsSettings: () => void;
}

export function ThreadsCard({
  lang,
  handle,
  followers,
  connectionMode,
  posts,
  bestHours,
  onOpenThreadsSettings,
}: ThreadsCardProps) {
  const t = COPY[lang];

  return (
    <div className="ph-card h-full min-h-0 p-5 flex flex-col gap-4 overflow-hidden">
      <div className="flex items-start justify-between gap-2 shrink-0">
        <div>
          <h2 className="text-base font-semibold text-white">{t.sections.threadsTitle}</h2>
          <p className="text-xs text-[#96A6BD] mt-0.5">{t.sections.threadsSub}</p>
        </div>

        <button
          type="button"
          onClick={onOpenThreadsSettings}
          className="px-2.5 py-1 rounded-full bg-white/[0.05] hover:bg-white/[0.1] border border-white/10 text-[11px] text-[#D6DFEC] whitespace-nowrap cursor-pointer"
        >
          {handle ? `@${handle}` : connectionMode}
          {followers > 0 ? ` · ${formatNum(followers, lang)}` : ''}
        </button>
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

      {/* Posts list with breakout / below badges */}
      <div className="flex-1 min-h-0 overflow-y-auto ph-scroll pr-1 flex flex-col gap-2">
        {posts.length > 0 ? (
          posts.slice(0, 5).map((post) => {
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
                  <span
                    className={`shrink-0 inline-flex items-center gap-1 text-[10px] font-semibold px-2 py-0.5 rounded-full border whitespace-nowrap ${badge.cls}`}
                  >
                    {post.status === 'viral' && <Flame className="w-3 h-3" />}
                    {badge.text}
                  </span>
                </div>

                <div className="flex items-center justify-between gap-2 text-[11px] text-[#96A6BD]">
                  <span className="ph-tabular">
                    {formatNum(post.views, lang)} views · {formatNum(post.likes, lang)} ♥ ·{' '}
                    {formatNum(post.replies, lang)} ↩ · {post.eng_rate.toFixed(2)}%
                  </span>
                  {post.permalink ? (
                    <button
                      type="button"
                      onClick={() =>
                        void postWindowAction('open_url', { url: post.permalink })
                      }
                      className="text-[#A78BFA] hover:underline inline-flex items-center gap-1 cursor-pointer"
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
