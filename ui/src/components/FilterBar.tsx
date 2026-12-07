import { Camera, LayoutGrid, Lock, RotateCcw } from 'lucide-react';
import { COPY } from '../lib/i18n';
import type { Lang, Period, ViewMode } from '../types';

interface FilterBarProps {
  lang: Lang;
  period: Period;
  selectedRepo: string;
  reposList: string[];
  viewMode: ViewMode;
  demoMode: boolean;
  githubUsername: string;
  layoutEditing: boolean;
  hasCustomLayout: boolean;
  onChangePeriod: (p: Period) => void;
  onChangeRepo: (repo: string) => void;
  onChangeView: (v: ViewMode) => void;
  onExportPng: () => void;
  onToggleLayoutEdit: () => void;
  onResetLayout: () => void;
}

const PERIODS: Period[] = ['7d', '30d', '90d', '1y', 'all'];
const VIEWS: ViewMode[] = ['analytics', 'hud'];

export function FilterBar({
  lang,
  period,
  selectedRepo,
  reposList,
  viewMode,
  demoMode,
  githubUsername,
  layoutEditing,
  hasCustomLayout,
  onChangePeriod,
  onChangeRepo,
  onChangeView,
  onExportPng,
  onToggleLayoutEdit,
  onResetLayout,
}: FilterBarProps) {
  const t = COPY[lang];
  const visibleRepos = reposList.slice(0, 5);

  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <div className="flex items-center gap-2 text-[11px] font-semibold uppercase tracking-[0.14em] text-[#B4C2D6]">
            <span>{t.eyebrowPrefix}</span>
            {demoMode && (
              <span className="t-badge-spring px-2 py-0.5 rounded-full bg-amber-400/15 border border-amber-400/40 text-amber-300 text-[10px] tracking-wider whitespace-nowrap">
                {t.demoBadge}
              </span>
            )}
          </div>
          <h1 className="mt-1 text-2xl sm:text-[28px] font-bold tracking-tight text-white leading-tight">
            {githubUsername ? `@${githubUsername}` : t.appName}{' '}
            <span className="font-normal text-[#96A6BD]">
              · {selectedRepo === 'all' ? t.allProjects : selectedRepo}
            </span>
          </h1>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          {/* Analytics / HUD segmented pill */}
          <div className="ph-pill-track" role="tablist">
            {VIEWS.map((v) => (
              <button
                key={v}
                type="button"
                role="tab"
                data-active={viewMode === v}
                onClick={() => onChangeView(v)}
                className="ph-pill-btn"
              >
                {t.views[v]}
              </button>
            ))}
          </div>

          <button
            type="button"
            onClick={onToggleLayoutEdit}
            className={`h-[34px] px-3.5 rounded-full border text-xs font-medium inline-flex items-center gap-1.5 whitespace-nowrap cursor-pointer transition-colors ${
              layoutEditing
                ? 'bg-[#5EEAD4]/20 hover:bg-[#5EEAD4]/30 border-[#5EEAD4]/60 text-[#5EEAD4]'
                : 'bg-white/[0.06] hover:bg-white/[0.12] border-white/12 text-[#F4F7FB]'
            }`}
          >
            {layoutEditing ? (
              <>
                <Lock className="w-3.5 h-3.5" />
                {t.lockLayout}
              </>
            ) : (
              <>
                <LayoutGrid className="w-3.5 h-3.5 text-[#5EEAD4]" />
                {t.editLayout}
              </>
            )}
          </button>

          {(layoutEditing || hasCustomLayout) && (
            <button
              type="button"
              onClick={onResetLayout}
              title={t.resetLayout}
              className="h-[34px] px-3 rounded-full bg-white/[0.06] hover:bg-white/[0.12] border border-white/12 text-xs font-medium text-[#D6DFEC] hover:text-white inline-flex items-center gap-1.5 whitespace-nowrap cursor-pointer transition-colors"
            >
              <RotateCcw className="w-3.5 h-3.5" />
              {t.resetLayout}
            </button>
          )}

          <button
            type="button"
            onClick={onExportPng}
            className="h-[34px] px-3.5 rounded-full bg-white/[0.06] hover:bg-white/[0.12] border border-white/12 text-xs font-medium text-[#F4F7FB] inline-flex items-center gap-1.5 whitespace-nowrap cursor-pointer transition-colors"
          >
            <Camera className="w-3.5 h-3.5 text-[#5EEAD4]" />
            {t.exportPng}
          </button>
        </div>
      </div>

      {/* Floating Glass Segmented Filter Pills (Projects + Periods) */}
      <div className="flex flex-wrap items-center gap-2.5">
        <div className="ph-pill-track flex-wrap">
          <button
            type="button"
            data-active={selectedRepo === 'all'}
            onClick={() => onChangeRepo('all')}
            className="ph-pill-btn"
          >
            {t.allProjects}
          </button>
          {visibleRepos.map((repo) => (
            <button
              key={repo}
              type="button"
              data-active={selectedRepo === repo}
              onClick={() => onChangeRepo(repo)}
              className="ph-pill-btn"
            >
              {repo}
            </button>
          ))}
        </div>

        <div className="ph-pill-track">
          {PERIODS.map((p) => (
            <button
              key={p}
              type="button"
              data-active={period === p}
              onClick={() => onChangePeriod(p)}
              className="ph-pill-btn"
            >
              {t.periods[p]}
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
