import {
  Bookmark,
  ExternalLink,
  Eye,
  Heart,
  Lightbulb,
  MessageCircle,
  RefreshCw,
  Users,
  Vote,
} from 'lucide-react';
import { COPY, formatNum, formatRelativeTime } from '../lib/i18n';
import { postWindowAction } from '../lib/utils';
import type { Lang, SourceStatus, VotbyIdeaRecord, VotbySummary } from '../types';

interface VotbyCardProps {
  lang: Lang;
  summary: VotbySummary;
  ideas: VotbyIdeaRecord[];
  source?: SourceStatus;
  checking: boolean;
  compact?: boolean;
  onCheckNow: () => void;
  onOpenSettings: () => void;
}

export function VotbyCard({
  lang,
  summary,
  ideas,
  source,
  checking,
  compact = false,
  onCheckNow,
  onOpenSettings,
}: VotbyCardProps) {
  const t = COPY[lang];
  const isUnconfigured =
    (!summary.user_id && ideas.length === 0) || source?.state === 'unconfigured';

  const profileUrl = summary.user_id
    ? `https://votby.ru/profile/${summary.user_id}`
    : 'https://votby.ru';

  const topStats = [
    {
      key: 'followers',
      label: t.sections.votbyFollowersLabel,
      value: summary.followers_count,
      icon: <Users className="w-3.5 h-3.5 text-[#34D399]" />,
    },
    {
      key: 'views',
      label: t.sections.votbyViewsLabel,
      value: summary.total_views,
      icon: <Eye className="w-3.5 h-3.5 text-[#38BDF8]" />,
    },
    {
      key: 'likes',
      label: t.sections.votbyLikesLabel,
      value: summary.total_likes,
      icon: <Heart className="w-3.5 h-3.5 text-[#FB7185]" />,
    },
    {
      key: 'bookmarks',
      label: t.sections.votbyBookmarksLabel,
      value: summary.total_bookmarks,
      icon: <Bookmark className="w-3.5 h-3.5 text-[#FBBF24]" />,
    },
    {
      key: 'comments',
      label: t.sections.votbyCommentsLabel,
      value: summary.total_comments,
      icon: <MessageCircle className="w-3.5 h-3.5 text-[#5EEAD4]" />,
    },
    {
      key: 'votes',
      label: t.sections.votbyVotesLabel,
      value: summary.total_votes,
      icon: <Vote className="w-3.5 h-3.5 text-[#A78BFA]" />,
    },
  ];

  const sortedIdeas = [...ideas].sort((a, b) => {
    const aComment = a.last_comment_at || '';
    const bComment = b.last_comment_at || '';
    const aHas = aComment.length > 0 ? 1 : 0;
    const bHas = bComment.length > 0 ? 1 : 0;
    if (bHas !== aHas) return bHas - aHas;
    if (bComment !== aComment) return bComment.localeCompare(aComment);
    return (b.created_at || '').localeCompare(a.created_at || '');
  });

  return (
    <div
      className={`ph-card h-full min-h-0 flex flex-col overflow-hidden ${
        compact ? 'p-4 gap-3' : 'p-5 gap-3.5'
      }`}
    >
      <div className="flex flex-wrap items-start justify-between gap-2 shrink-0">
        <div>
          <div className="flex items-center gap-2">
            <Lightbulb className="w-4 h-4 text-[#FBBF24] shrink-0" />
            <h2 className="text-base font-semibold text-white">{t.sections.votbyTitle}</h2>
            {summary.user_name && (
              <span className="ph-tabular text-[11px] px-2 py-0.5 rounded-full bg-white/8 border border-white/12 text-[#D6DFEC] whitespace-nowrap">
                {summary.user_name} · {summary.published_count}
                {summary.total_user_ideas > summary.published_count
                  ? ` / ${summary.total_user_ideas}`
                  : ''}
              </span>
            )}
          </div>
          <p className="text-xs text-[#96A6BD] mt-0.5">{t.sections.votbySub}</p>
        </div>

        <div className="flex items-center gap-2 shrink-0">
          {summary.user_id && (
            <button
              type="button"
              onClick={() => void postWindowAction('open_url', { url: profileUrl })}
              className="h-7 px-2.5 rounded-full bg-white/[0.06] hover:bg-white/[0.12] border border-white/12 text-[11px] font-medium text-[#D6DFEC] hover:text-white inline-flex items-center gap-1.5 whitespace-nowrap cursor-pointer"
            >
              <ExternalLink className="w-3 h-3" />
              {t.sections.votbyOpenProfile}
            </button>
          )}
          <button
            type="button"
            onClick={onCheckNow}
            disabled={checking}
            className="h-7 px-2.5 rounded-full bg-[#FBBF24]/15 hover:bg-[#FBBF24]/25 border border-[#FBBF24]/40 text-[11px] font-medium text-[#FDE68A] inline-flex items-center gap-1.5 whitespace-nowrap cursor-pointer"
          >
            <RefreshCw className={`w-3 h-3 ${checking ? 'animate-spin' : ''}`} />
            {t.sections.checkNow}
          </button>
        </div>
      </div>

      {isUnconfigured ? (
        <div className="rounded-xl border border-dashed border-white/15 bg-white/[0.02] p-4 flex items-center justify-between gap-3">
          <span className="text-xs text-[#B4C2D6]">{t.sections.votbyConfigure}</span>
          <button
            type="button"
            onClick={onOpenSettings}
            className="h-8 px-3.5 rounded-lg bg-[#FBBF24] hover:bg-[#f5b415] text-[#171204] text-xs font-semibold whitespace-nowrap cursor-pointer"
          >
            {t.openSettings}
          </button>
        </div>
      ) : (
        <>
          {/* Aggregate stats matching votby.ru highlighted KPIs + account followers */}
          <div className="w-full shrink-0" style={{ containerType: 'inline-size' }}>
            <div className="grid grid-cols-6 gap-1.5">
              {topStats.map((st) => (
                <div
                  key={st.key}
                  className="rounded-xl border border-white/10 bg-white/[0.03] px-2 py-2 flex flex-col justify-between gap-1 min-w-0"
                >
                  <div className="flex items-center justify-between gap-1">
                    {st.icon}
                    <span className="ph-tabular text-sm font-semibold text-white shrink-0">
                      {formatNum(st.value, lang)}
                    </span>
                  </div>
                  <span
                    className="text-[#B4C2D6] whitespace-nowrap leading-none"
                    style={{ fontSize: 'clamp(7.5px, 1.85cqw, 10px)' }}
                  >
                    {st.label}
                  </span>
                </div>
              ))}
            </div>
          </div>

          {/* Per-idea breakdown rows (sorted by latest comment) */}
          {sortedIdeas.length > 0 ? (
            <div className="flex-1 min-h-0 overflow-y-auto ph-scroll pr-1 flex flex-col gap-2">
              {sortedIdeas.map((idea) => (
                <div
                  key={idea.id}
                  onClick={() => void postWindowAction('open_url', { url: idea.url })}
                  className="rounded-xl border border-white/10 bg-white/[0.03] hover:bg-white/[0.06] hover:border-white/20 px-3 py-2 transition-colors cursor-pointer flex flex-col gap-1.5 shrink-0"
                >
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="min-w-0 flex-1">
                      <div className="text-xs font-medium text-[#F4F7FB] truncate">{idea.title}</div>
                      <div className="text-[11px] text-[#96A6BD] mt-0.5 flex flex-wrap items-center gap-2">
                        {idea.platform && <span>{idea.platform}</span>}
                        {idea.stage && <span>· {idea.stage}</span>}
                        {idea.last_comment_at ? (
                          <span className="ph-tabular text-[#5EEAD4]">
                            · {t.sections.votbyLastCommentPrefix} {formatRelativeTime(idea.last_comment_at, lang)}
                          </span>
                        ) : (
                          idea.created_at && (
                            <span className="ph-tabular">· {formatRelativeTime(idea.created_at, lang)}</span>
                          )
                        )}
                      </div>
                    </div>

                    <div className="ph-tabular flex flex-wrap items-center gap-3 text-xs text-[#D6DFEC] shrink-0">
                      <span className="inline-flex items-center gap-1 whitespace-nowrap" title={t.sections.votbyViewsLabel}>
                        <Eye className="w-3.5 h-3.5 text-[#38BDF8]" />
                        {formatNum(idea.views, lang)}
                      </span>
                      <span className="inline-flex items-center gap-1 whitespace-nowrap" title={t.sections.votbyLikesLabel}>
                        <Heart className="w-3.5 h-3.5 text-[#FB7185]" />
                        {formatNum(idea.likes, lang)}
                      </span>
                      <span className="inline-flex items-center gap-1 whitespace-nowrap" title={t.sections.votbyBookmarksLabel}>
                        <Bookmark className="w-3.5 h-3.5 text-[#FBBF24]" />
                        {formatNum(idea.bookmarks, lang)}
                      </span>
                      <span className="inline-flex items-center gap-1 whitespace-nowrap" title={t.sections.votbyCommentsLabel}>
                        <MessageCircle className="w-3.5 h-3.5 text-[#5EEAD4]" />
                        {formatNum(idea.comments, lang)}
                      </span>
                      <span
                        className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full bg-[#A78BFA]/15 border border-[#A78BFA]/35 text-[#DDD6FE] font-semibold whitespace-nowrap"
                        title={t.sections.votbyVotesLabel}
                      >
                        <Vote className="w-3 h-3" />
                        {formatNum(idea.votes_total, lang)}
                      </span>
                    </div>
                  </div>

                  {/* Per-idea 4 poll choices */}
                  <div className="w-full" style={{ containerType: 'inline-size' }}>
                    <div
                      className="ph-tabular flex flex-nowrap items-center gap-1 leading-tight"
                      style={{ fontSize: 'clamp(7.5px, 1.82cqw, 10.5px)' }}
                    >
                      <span className="px-1.5 py-0.5 rounded-md bg-white/[0.04] border border-white/8 text-[#FDE68A] whitespace-nowrap shrink-0">
                        {t.sections.votbyPay}: {formatNum(idea.ready_to_pay, lang)}
                      </span>
                      <span className="px-1.5 py-0.5 rounded-md bg-white/[0.04] border border-white/8 text-[#6EE7B7] whitespace-nowrap shrink-0">
                        {t.sections.votbyUse}: {formatNum(idea.ready_to_use, lang)}
                      </span>
                      <span className="px-1.5 py-0.5 rounded-md bg-white/[0.04] border border-white/8 text-[#DDD6FE] whitespace-nowrap shrink-0">
                        {t.sections.votbyParticipate}: {formatNum(idea.ready_to_participate, lang)}
                      </span>
                      <span className="px-1.5 py-0.5 rounded-md bg-white/[0.04] border border-white/8 text-[#BAE6FD] whitespace-nowrap shrink-0">
                        {t.sections.votbyInvest}: {formatNum(idea.ready_to_invest, lang)}
                      </span>
                    </div>
                  </div>
                </div>
              ))}
            </div>
          ) : (
            <div className="rounded-xl border border-white/8 bg-white/[0.02] px-3.5 py-3 text-xs text-[#96A6BD]">
              {source?.state === 'error' && source.message ? source.message : t.sections.votbyNoIdeas}
            </div>
          )}
        </>
      )}
    </div>
  );
}
