import { HeartHandshake, ExternalLink, RefreshCw } from 'lucide-react';
import { COPY, formatNum, formatRelativeTime } from '../lib/i18n';
import { postWindowAction } from '../lib/utils';
import type { DonationRecord, FundraiseProgress, Lang } from '../types';

interface DonationsCardProps {
  lang: Lang;
  donations: DonationRecord[];
  fundraise: FundraiseProgress;
  checking: boolean;
  onCheckNow: () => void;
}

export function DonationsCard({
  lang,
  donations,
  fundraise,
  checking,
  onCheckNow,
}: DonationsCardProps) {
  const t = COPY[lang];

  const hasGoal = fundraise.collected !== null && fundraise.goal !== null && fundraise.goal > 0;
  const pct = hasGoal
    ? Math.min(100, Math.round(((fundraise.collected ?? 0) / (fundraise.goal ?? 1)) * 100))
    : 0;

  return (
    <div className="ph-card h-full min-h-0 p-5 flex flex-col gap-4 overflow-hidden">
      <div className="flex items-start justify-between gap-2 shrink-0">
        <div>
          <h2 className="text-base font-semibold text-white">{t.sections.donationsTitle}</h2>
          <p className="text-xs text-[#96A6BD] mt-0.5">{t.sections.donationsSub}</p>
        </div>

        <button
          type="button"
          onClick={onCheckNow}
          disabled={checking}
          className="h-7 px-2.5 rounded-full bg-[#34D399]/15 hover:bg-[#34D399]/25 border border-[#34D399]/40 text-[11px] font-medium text-[#34D399] inline-flex items-center gap-1.5 whitespace-nowrap cursor-pointer"
        >
          <RefreshCw className={`w-3 h-3 ${checking ? 'animate-spin' : ''}`} />
          {t.sections.checkNow}
        </button>
      </div>

      {/* Public fundraise page box */}
      {fundraise.url && (
        <div className="rounded-xl border border-white/10 bg-white/[0.03] px-3.5 py-2.5 flex flex-col gap-2 shrink-0">
          <div className="flex items-center justify-between gap-2 text-xs">
            <span className="inline-flex items-center gap-1.5 font-medium text-[#F4F7FB]">
              <HeartHandshake className="w-3.5 h-3.5 text-[#34D399]" />
              {t.sections.fundraiseGoal}
            </span>
            <button
              type="button"
              onClick={() => void postWindowAction('open_url', { url: fundraise.url })}
              className="text-[11px] text-[#34D399] hover:underline inline-flex items-center gap-1 cursor-pointer whitespace-nowrap"
            >
              {t.sections.openPage}
              <ExternalLink className="w-3 h-3" />
            </button>
          </div>

          {hasGoal ? (
            <>
              <div className="flex items-baseline justify-between text-xs">
                <span className="ph-tabular font-semibold text-white">
                  {formatNum(fundraise.collected ?? 0, lang)} ₽
                </span>
                <span className="ph-tabular text-[#96A6BD]">
                  / {formatNum(fundraise.goal ?? 0, lang)} ₽ ({pct}%)
                </span>
              </div>
              <div className="w-full h-1.5 rounded-full bg-white/8 overflow-hidden">
                <div
                  className="h-full rounded-full bg-[#34D399] transition-all duration-300"
                  style={{ width: `${pct}%` }}
                />
              </div>
            </>
          ) : fundraise.collected !== null ? (
            <div className="ph-tabular text-sm font-semibold text-white">
              {formatNum(fundraise.collected, lang)} ₽
            </div>
          ) : (
            <p className="text-[11px] text-[#96A6BD] leading-relaxed">
              {fundraise.status === 'counter_hidden'
                ? t.sections.counterHidden
                : fundraise.error || t.sections.counterHidden}
            </p>
          )}
        </div>
      )}

      {/* OAuth API donations feed */}
      <div className="flex-1 min-h-0 overflow-y-auto ph-scroll pr-1 flex flex-col gap-2">
        {donations.length > 0 ? (
          donations.slice(0, 6).map((don) => (
            <div
              key={don.operation_id}
              className={`rounded-xl border px-3.5 py-2.5 flex items-center justify-between gap-3 ${
                don.is_new
                  ? 't-badge-spring border-[#34D399]/50 bg-[#34D399]/10'
                  : 'border-white/10 bg-white/[0.03]'
              }`}
            >
              <div className="min-w-0">
                <div className="text-xs font-medium text-white truncate">
                  {don.message || don.title || 'YooMoney'}
                </div>
                <div className="text-[11px] text-[#96A6BD] mt-0.5">
                  {formatRelativeTime(don.datetime, lang)}
                  {don.label ? ` · ${don.label}` : ''}
                </div>
              </div>
              <div className="ph-tabular text-sm font-bold text-[#34D399] whitespace-nowrap">
                +{formatNum(don.amount, lang)} ₽
              </div>
            </div>
          ))
        ) : (
          <div className="rounded-xl border border-dashed border-white/15 px-4 py-6 text-center text-xs text-[#96A6BD]">
            {t.sections.noDonations}
          </div>
        )}
      </div>
    </div>
  );
}
