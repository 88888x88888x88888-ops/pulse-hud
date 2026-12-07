import { useState } from 'react';
import { ChevronDown, ChevronRight, Download, ExternalLink, Globe } from 'lucide-react';
import { COPY, formatBytes, formatNum } from '../lib/i18n';
import { postWindowAction } from '../lib/utils';
import type { Lang, RepoReferrer, RepoSummary } from '../types';

interface ReleasesCardProps {
  lang: Lang;
  repos: RepoSummary[];
  referrers: RepoReferrer[];
}

export function ReleasesCard({ lang, repos, referrers }: ReleasesCardProps) {
  const t = COPY[lang];
  const firstExpandable = repos.find((r) => r.total_downloads > 0 && r.releases.length > 0)?.name ?? null;
  const [openRepo, setOpenRepo] = useState<string | null>(firstExpandable);
  const [openOlderTags, setOpenOlderTags] = useState<Record<string, boolean>>({});
  const maxDownloads = Math.max(1, ...repos.map((r) => r.total_downloads));
  const maxRef = Math.max(1, ...referrers.map((r) => r.count));

  const toggleOlderTag = (key: string) => {
    setOpenOlderTags((prev) => ({ ...prev, [key]: !prev[key] }));
  };

  return (
    <div className="ph-card h-full min-h-0 p-5 flex flex-col gap-4 overflow-hidden">
      <div className="flex items-start justify-between gap-2 shrink-0">
        <div>
          <h2 className="text-base font-semibold text-white">{t.sections.releasesTitle}</h2>
          <p className="text-xs text-[#96A6BD] mt-0.5">{t.sections.releasesSub}</p>
        </div>
      </div>

      {/* Expandable accordion rows (Tremor BarList style) */}
      <div className="flex-1 min-h-0 overflow-y-auto ph-scroll pr-1 flex flex-col gap-2">
        {repos.map((repo) => {
          const canExpand = repo.total_downloads > 0 && repo.releases.length > 0;
          const isOpen = canExpand && openRepo === repo.name;
          const pct =
            repo.total_downloads > 0
              ? Math.max(6, Math.round((repo.total_downloads / maxDownloads) * 100))
              : 0;

          return (
            <div
              key={repo.name}
              className="rounded-xl border border-white/10 bg-white/[0.03] overflow-hidden"
            >
              <button
                type="button"
                disabled={!canExpand}
                onClick={() => canExpand && setOpenRepo(isOpen ? null : repo.name)}
                className={`w-full px-3.5 py-2.5 flex flex-col gap-1.5 text-left transition-colors ${
                  canExpand ? 'hover:bg-white/[0.04] cursor-pointer' : 'cursor-default opacity-85'
                }`}
              >
                <div className="flex items-center justify-between gap-2">
                  <span className="inline-flex items-center gap-1.5 text-sm font-medium text-white truncate">
                    {canExpand ? (
                      isOpen ? (
                        <ChevronDown className="w-4 h-4 text-[#5EEAD4] shrink-0" />
                      ) : (
                        <ChevronRight className="w-4 h-4 text-[#96A6BD] shrink-0" />
                      )
                    ) : (
                      <span className="w-4 shrink-0" />
                    )}
                    <span className="truncate">{repo.name}</span>
                    {repo.latest_tag && (
                      <span className="ph-tabular text-[11px] px-1.5 py-0.5 rounded bg-white/8 text-[#B4C2D6]">
                        {repo.latest_tag}
                      </span>
                    )}
                  </span>

                  <span
                    className={`ph-tabular text-xs font-semibold inline-flex items-center gap-1 whitespace-nowrap ${
                      repo.total_downloads > 0 ? 'text-[#5EEAD4]' : 'text-[#96A6BD]'
                    }`}
                  >
                    <Download className="w-3.5 h-3.5" />
                    {formatNum(repo.total_downloads, lang)}
                  </span>
                </div>

                <div className="w-full h-1.5 rounded-full bg-white/8 overflow-hidden">
                  {pct > 0 && (
                    <div
                      className="h-full rounded-full bg-gradient-to-r from-[#5EEAD4] to-[#38BDF8] transition-all duration-300"
                      style={{ width: `${pct}%` }}
                    />
                  )}
                </div>
              </button>

              {isOpen && (
                <div className="px-3.5 pb-3 pt-2 border-t border-white/8 flex flex-col gap-2.5 bg-[#09111f]/50">
                  {repo.releases.map((rel, idx) => {
                    const relKey = `${repo.name}::${rel.tag}`;
                    const relExpanded = idx === 0 || Boolean(openOlderTags[relKey]);
                    return (
                      <div
                        key={rel.tag}
                        className="rounded-lg border border-white/8 bg-white/[0.02] px-2.5 py-2 flex flex-col gap-1.5"
                      >
                        <button
                          type="button"
                          onClick={() => idx > 0 && toggleOlderTag(relKey)}
                          className={`w-full flex items-center justify-between gap-2 text-xs ${
                            idx > 0 ? 'cursor-pointer hover:text-white' : 'cursor-default'
                          }`}
                        >
                          <span className="inline-flex items-center gap-1.5 text-[#D6DFEC] font-medium">
                            {idx > 0 &&
                              (relExpanded ? (
                                <ChevronDown className="w-3.5 h-3.5 text-[#96A6BD]" />
                              ) : (
                                <ChevronRight className="w-3.5 h-3.5 text-[#96A6BD]" />
                              ))}
                            <span className="ph-tabular text-white">{rel.tag}</span>
                            {rel.published_at && (
                              <span className="text-[10px] text-[#96A6BD]">
                                {rel.published_at.slice(0, 10)}
                              </span>
                            )}
                          </span>
                          <span className="ph-tabular text-[11px] font-semibold text-[#5EEAD4]">
                            {formatNum(rel.total_downloads, lang)}
                          </span>
                        </button>

                        {relExpanded && (
                          <div className="flex flex-col gap-1.5 pt-1 border-t border-white/6">
                            {rel.assets.map((asset) => {
                              const assetPct =
                                asset.downloads > 0
                                  ? Math.max(
                                      4,
                                      Math.round(
                                        (asset.downloads / Math.max(1, rel.total_downloads)) * 100,
                                      ),
                                    )
                                  : 0;
                              return (
                                <div
                                  key={asset.name}
                                  className="flex items-center justify-between gap-3 text-xs py-0.5"
                                >
                                  <div className="min-w-0 flex-1">
                                    <div className="flex items-center justify-between gap-2">
                                      <span className="text-[#D6DFEC] truncate font-mono text-[11px]">
                                        {asset.name}
                                      </span>
                                      <span className="text-[#96A6BD] text-[10px] whitespace-nowrap">
                                        {formatBytes(asset.size_bytes, lang)}
                                      </span>
                                    </div>
                                    <div className="mt-1 w-full h-1 rounded-full bg-white/6 overflow-hidden">
                                      {assetPct > 0 && (
                                        <div
                                          className="h-full rounded-full bg-[#38BDF8]/80"
                                          style={{ width: `${assetPct}%` }}
                                        />
                                      )}
                                    </div>
                                  </div>
                                  <span
                                    className={`ph-tabular text-xs font-medium w-12 text-right ${
                                      asset.downloads > 0 ? 'text-white' : 'text-[#96A6BD]'
                                    }`}
                                  >
                                    {formatNum(asset.downloads, lang)}
                                  </span>
                                </div>
                              );
                            })}
                          </div>
                        )}
                      </div>
                    );
                  })}

                  <button
                    type="button"
                    onClick={() =>
                      void postWindowAction('open_url', {
                        url: `https://github.com/${repo.full_name}`,
                      })
                    }
                    className="self-start text-[11px] text-[#5EEAD4] hover:underline inline-flex items-center gap-1 cursor-pointer"
                  >
                    <ExternalLink className="w-3 h-3" />
                    github.com/{repo.full_name}
                  </button>
                </div>
              )}
            </div>
          );
        })}
      </div>

      {/* Referrers block (including threads.com attribution) */}
      <div className="pt-3 border-t border-white/10 shrink-0">
        <div className="text-[11px] font-semibold uppercase tracking-wider text-[#B4C2D6] mb-2">
          {t.sections.referrersTitle}
        </div>
        {referrers.length > 0 ? (
          <div className="flex flex-col gap-1.5">
            {referrers.slice(0, 5).map((rf) => {
              const isThreads = rf.referrer.toLowerCase().includes('threads');
              const w = Math.max(8, Math.round((rf.count / maxRef) * 100));
              return (
                <div
                  key={rf.referrer}
                  className="relative flex items-center justify-between text-xs py-1 px-2 rounded-lg overflow-hidden"
                >
                  <div
                    className={`absolute inset-y-0 left-0 rounded-lg ${
                      isThreads ? 'bg-[#A78BFA]/20' : 'bg-white/[0.06]'
                    }`}
                    style={{ width: `${w}%` }}
                  />
                  <span className="relative inline-flex items-center gap-1.5 text-[#F4F7FB]">
                    <Globe
                      className={`w-3.5 h-3.5 ${isThreads ? 'text-[#A78BFA]' : 'text-[#96A6BD]'}`}
                    />
                    {rf.referrer}
                  </span>
                  <span className="relative ph-tabular text-[#D6DFEC]">
                    {formatNum(rf.count, lang)} · {formatNum(rf.uniques, lang)} uniq
                  </span>
                </div>
              );
            })}
          </div>
        ) : (
          <p className="text-xs text-[#96A6BD] leading-relaxed">{t.sections.noReferrers}</p>
        )}
      </div>
    </div>
  );
}
