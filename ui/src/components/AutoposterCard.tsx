import {
  CalendarClock,
  CheckCircle2,
  Clock,
  ExternalLink,
  Image as ImageIcon,
  MessageSquare,
  RefreshCw,
} from 'lucide-react';
import { COPY, formatPublishCountdown, formatRelativeTime } from '../lib/i18n';
import { postWindowAction } from '../lib/utils';
import type { AutoposterPostItem, AutoposterSummary, Lang, SourceStatus } from '../types';

interface AutoposterCardProps {
  lang: Lang;
  autoposter?: AutoposterSummary;
  source?: SourceStatus;
  checking: boolean;
  compact?: boolean;
  onCheckNow: () => void;
  onOpenSettings: () => void;
}

function stateBadge(item: AutoposterPostItem, t: (typeof COPY)[Lang]) {
  switch (item.state) {
    case 'scheduled':
      return {
        label: t.sections.autoposterStateScheduled,
        cls: 'bg-[#5EEAD4]/15 text-[#5EEAD4] border-[#5EEAD4]/35',
      };
    case 'due':
      return {
        label: t.sections.autoposterStateDue,
        cls: 'bg-sky-400/15 text-sky-300 border-sky-400/35',
      };
    case 'overdue':
      return {
        label: t.sections.autoposterStateOverdue,
        cls: 'bg-rose-400/15 text-rose-300 border-rose-400/35',
      };
    default:
      return {
        label: t.sections.autoposterStateDraft,
        cls: 'bg-amber-400/15 text-amber-200 border-amber-400/35',
      };
  }
}

export function AutoposterCard({
  lang,
  autoposter,
  source,
  checking,
  compact = false,
  onCheckNow,
  onOpenSettings,
}: AutoposterCardProps) {
  const t = COPY[lang];
  const isUnconfigured =
    !autoposter ||
    ((!autoposter.repo && !autoposter.local_dir) &&
      (!source || source.state === 'unconfigured'));

  const actionsUrl =
    autoposter?.last_run?.html_url ||
    (autoposter?.repo ? `https://github.com/${autoposter.repo}/actions` : '');

  const runBadge = (() => {
    const run = autoposter?.last_run;
    if (!run) return null;
    if (run.status !== 'completed') {
      return {
        text: t.sections.autoposterRunRunning,
        cls: 'bg-amber-400/15 text-amber-200 border-amber-400/35',
      };
    }
    if (run.conclusion === 'success') {
      return {
        text: `${t.sections.autoposterRunOk} · ${formatRelativeTime(run.updated_at || run.created_at, lang)}`,
        cls: 'bg-emerald-400/15 text-emerald-300 border-emerald-400/30',
      };
    }
    return {
      text: `${t.sections.autoposterRunErr} (${run.conclusion || 'fail'})`,
      cls: 'bg-rose-400/15 text-rose-300 border-rose-400/35',
    };
  })();

  const recentLimit = compact ? 2 : 3;

  return (
    <div
      className={`ph-card h-full min-h-0 flex flex-col overflow-hidden ${
        compact ? 'p-4 gap-3' : 'p-5 gap-3.5'
      }`}
    >
      {/* Header */}
      <div className="flex flex-wrap items-start justify-between gap-2 shrink-0">
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <CalendarClock className="w-4 h-4 text-[#5EEAD4] shrink-0" />
            <h2 className="text-base font-semibold text-white whitespace-nowrap">
              {t.sections.autoposterTitle}
            </h2>
            {!isUnconfigured && (
              <span
                className={`text-[10px] font-semibold px-2 py-0.5 rounded-full border whitespace-nowrap ${
                  autoposter.post_send
                    ? 'bg-emerald-400/15 text-emerald-300 border-emerald-400/35'
                    : 'bg-amber-400/15 text-amber-200 border-amber-400/35'
                }`}
              >
                {autoposter.post_send ? t.sections.autoposterSendOn : t.sections.autoposterSendOff}
              </span>
            )}
            {!isUnconfigured && autoposter.actions_auto_refresh && (
              <span className="text-[10px] font-medium px-2 py-0.5 rounded-full bg-white/[0.06] border border-white/12 text-[#B4C2D6] whitespace-nowrap">
                {t.sections.autoposterAutoRefresh}
              </span>
            )}
          </div>
          {!compact && (
            <p className="text-xs text-[#96A6BD] mt-0.5">{t.sections.autoposterSub}</p>
          )}
        </div>

        <div className="flex items-center gap-2 shrink-0">
          {actionsUrl && (
            <button
              type="button"
              onClick={() => void postWindowAction('open_url', { url: actionsUrl })}
              className="h-7 px-2.5 rounded-full bg-white/[0.06] hover:bg-white/[0.12] border border-white/12 text-[11px] font-medium text-[#D6DFEC] hover:text-white inline-flex items-center gap-1.5 whitespace-nowrap cursor-pointer"
            >
              <ExternalLink className="w-3 h-3" />
              {t.sections.autoposterActions}
            </button>
          )}
          <button
            type="button"
            onClick={onCheckNow}
            disabled={checking}
            className="h-7 px-2.5 rounded-full bg-[#5EEAD4]/15 hover:bg-[#5EEAD4]/25 border border-[#5EEAD4]/40 text-[11px] font-medium text-[#CCFBF1] inline-flex items-center gap-1.5 whitespace-nowrap cursor-pointer"
          >
            <RefreshCw className={`w-3 h-3 ${checking ? 'animate-spin' : ''}`} />
            {t.sections.checkNow}
          </button>
        </div>
      </div>

      {isUnconfigured ? (
        <div className="rounded-xl border border-dashed border-white/15 bg-white/[0.02] p-4 flex items-center justify-between gap-3">
          <span className="text-xs text-[#B4C2D6]">{t.sections.autoposterConfigure}</span>
          <button
            type="button"
            onClick={onOpenSettings}
            className="h-8 px-3.5 rounded-lg bg-[#5EEAD4] hover:bg-[#4cd5bf] text-[#07151c] text-xs font-semibold whitespace-nowrap cursor-pointer"
          >
            {t.openSettings}
          </button>
        </div>
      ) : (
        <>
          {/* Compact Status + Counters Strip */}
          <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-white/10 bg-white/[0.03] px-3 py-2 shrink-0 text-[11px]">
            <div className="ph-tabular flex flex-wrap items-center gap-2 text-[#D6DFEC]">
              <span className="px-2 py-0.5 rounded-md bg-white/[0.05] border border-white/10 whitespace-nowrap">
                {t.sections.autoposterQueue}:{' '}
                <strong className="text-white">{autoposter.queued_count}</strong>
              </span>
              <span className="px-2 py-0.5 rounded-md bg-white/[0.05] border border-white/10 whitespace-nowrap">
                {t.sections.autoposterDrafts}:{' '}
                <strong className="text-white">{autoposter.draft_count}</strong>
              </span>
              <span className="px-2 py-0.5 rounded-md bg-white/[0.05] border border-white/10 whitespace-nowrap">
                {t.sections.autoposterPublished}:{' '}
                <strong className="text-emerald-300">{autoposter.published_count}</strong>
              </span>
            </div>

            {runBadge && (
              <button
                type="button"
                onClick={() =>
                  actionsUrl && void postWindowAction('open_url', { url: actionsUrl })
                }
                className={`px-2 py-0.5 rounded-full border text-[10px] font-semibold whitespace-nowrap cursor-pointer ${runBadge.cls}`}
              >
                {runBadge.text}
              </button>
            )}
          </div>

          {source?.state === 'error' && source.message && (
            <div className="rounded-lg border border-rose-400/25 bg-rose-400/10 px-3 py-1.5 text-[11px] text-rose-200 shrink-0 truncate">
              {source.message}
            </div>
          )}

          {/* Scrollable Queue + Recent Published */}
          <div className="flex-1 min-h-0 overflow-y-auto ph-scroll pr-1 flex flex-col gap-2">
            {autoposter.upcoming.length > 0 ? (
              autoposter.upcoming.map((item) => {
                const badge = stateBadge(item, t);
                return (
                  <div
                    key={item.id}
                    className="rounded-xl border border-white/10 bg-white/[0.03] px-3 py-2 flex flex-col gap-1.5 shrink-0"
                  >
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div className="ph-tabular flex flex-wrap items-center gap-1.5 text-[11px] text-[#D6DFEC]">
                        <Clock className="w-3.5 h-3.5 text-[#5EEAD4] shrink-0" />
                        <span className="font-semibold text-white whitespace-nowrap">
                          {item.publish_at || '—'}
                        </span>
                        <span className="text-[#96A6BD] whitespace-nowrap">
                          ({formatPublishCountdown(item.publish_at, lang)})
                        </span>
                      </div>

                      <div className="flex items-center gap-1.5 shrink-0">
                        {item.language && (
                          <span className="px-1.5 py-0.5 rounded bg-white/[0.06] border border-white/10 text-[10px] font-semibold uppercase text-[#D6DFEC] whitespace-nowrap">
                            {item.language}
                          </span>
                        )}
                        {item.media_count > 0 && (
                          <span className="inline-flex items-center gap-1 px-1.5 py-0.5 rounded bg-white/[0.06] border border-white/10 text-[10px] text-[#B4C2D6] whitespace-nowrap">
                            <ImageIcon className="w-3 h-3" />
                            {item.media_count}
                          </span>
                        )}
                        {item.has_comment && (
                          <span className="inline-flex items-center gap-1 px-1.5 py-0.5 rounded bg-white/[0.06] border border-white/10 text-[10px] text-[#B4C2D6] whitespace-nowrap">
                            <MessageSquare className="w-3 h-3" />
                            {t.sections.autoposterCommentTag}
                          </span>
                        )}
                        <span
                          className={`text-[10px] font-semibold px-2 py-0.5 rounded-full border whitespace-nowrap ${badge.cls}`}
                        >
                          {badge.label}
                        </span>
                      </div>
                    </div>

                    <p className="text-xs text-[#F4F7FB] line-clamp-2 leading-relaxed">
                      {item.preview || item.filename}
                    </p>
                  </div>
                );
              })
            ) : (
              <div className="rounded-xl border border-white/8 bg-white/[0.02] px-3.5 py-2.5 text-xs text-[#96A6BD] shrink-0">
                {t.sections.autoposterNoUpcoming}
              </div>
            )}

            {autoposter.recent_published.length > 0 && (
              <div className="pt-1 flex flex-col gap-1.5 shrink-0">
                <div className="text-[10px] font-semibold uppercase tracking-wider text-[#96A6BD] px-1">
                  {t.sections.autoposterRecentTitle}
                </div>
                {autoposter.recent_published.slice(0, recentLimit).map((item) => (
                  <div
                    key={item.id}
                    onClick={() =>
                      item.published_url &&
                      void postWindowAction('open_url', { url: item.published_url })
                    }
                    className={`rounded-xl border border-white/8 bg-white/[0.02] px-3 py-2 flex items-center justify-between gap-2 ${
                      item.published_url
                        ? 'hover:bg-white/[0.06] hover:border-white/20 cursor-pointer transition-colors'
                        : ''
                    }`}
                  >
                    <div className="min-w-0 flex items-center gap-2">
                      <CheckCircle2 className="w-3.5 h-3.5 text-emerald-400 shrink-0" />
                      <div className="min-w-0">
                        <div className="text-xs text-[#D6DFEC] truncate">
                          {item.preview || item.filename}
                        </div>
                        <div className="ph-tabular text-[10px] text-[#96A6BD] flex items-center gap-1.5">
                          <span>{item.publish_at}</span>
                          {item.language && <span className="uppercase">· {item.language}</span>}
                        </div>
                      </div>
                    </div>
                    {item.published_url && (
                      <ExternalLink className="w-3.5 h-3.5 text-[#5EEAD4] shrink-0" />
                    )}
                  </div>
                ))}
              </div>
            )}
          </div>
        </>
      )}
    </div>
  );
}
