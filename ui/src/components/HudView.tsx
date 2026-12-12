import { useMemo } from 'react';
import type * as echartsType from 'echarts/core';
import { KpiGrid } from './KpiGrid';
import { MainTrendChart } from './MainTrendChart';
import { ModularGrid, type ModularModuleItem } from './ModularGrid';
import { RepoDonutCard } from './RepoDonutCard';
import { VotbyCard } from './VotbyCard';
import { AutoposterCard } from './AutoposterCard';
import { COPY } from '../lib/i18n';
import type { GridItemLayout } from '../lib/layout';
import type { DashboardResponse, DailyPoint, Lang } from '../types';

interface HudViewProps {
  lang: Lang;
  data: DashboardResponse;
  visibleSeries: DailyPoint[];
  layout: GridItemLayout[];
  layoutEditing: boolean;
  checkingVotby: boolean;
  onChangeLayout: (next: GridItemLayout[]) => void;
  onCommitLayout: (next: GridItemLayout[]) => void;
  onCheckVotby: () => void;
  onOpenVotbySettings: () => void;
  onCheckAutoposter: () => void;
  onOpenAutoposterSettings: () => void;
  onChartReady?: (instance: echartsType.ECharts | null) => void;
}

export function HudView({
  lang,
  data,
  visibleSeries,
  layout,
  layoutEditing,
  checkingVotby,
  onChangeLayout,
  onCommitLayout,
  onCheckVotby,
  onOpenVotbySettings,
  onCheckAutoposter,
  onOpenAutoposterSettings,
  onChartReady,
}: HudViewProps) {
  const t = COPY[lang];

  const modules = useMemo<ModularModuleItem[]>(
    () => [
      {
        id: 'trend',
        title: t.modules.trend,
        render: () => (
          <MainTrendChart
            lang={lang}
            series={visibleSeries}
            repos={data.repos}
            height="100%"
            onChartReady={onChartReady}
          />
        ),
      },
      {
        id: 'donut',
        title: t.modules.donut,
        render: () => <RepoDonutCard lang={lang} repos={data.repos} compact />,
      },
      {
        id: 'autoposter',
        title: t.modules.autoposter,
        render: () => (
          <AutoposterCard
            lang={lang}
            autoposter={data.autoposter}
            source={data.sources.autoposter}
            checking={checkingVotby}
            compact
            onCheckNow={onCheckAutoposter}
            onOpenSettings={onOpenAutoposterSettings}
          />
        ),
      },
      {
        id: 'votby',
        title: t.modules.votby,
        render: () => (
          <VotbyCard
            lang={lang}
            summary={data.votby_summary}
            ideas={data.votby_ideas}
            source={data.sources.votby}
            checking={checkingVotby}
            compact
            onCheckNow={onCheckVotby}
            onOpenSettings={onOpenVotbySettings}
          />
        ),
      },
    ],
    [
      lang,
      t.modules,
      visibleSeries,
      data.repos,
      data.votby_summary,
      data.votby_ideas,
      data.sources.votby,
      data.autoposter,
      data.sources.autoposter,
      checkingVotby,
      onCheckVotby,
      onOpenVotbySettings,
      onCheckAutoposter,
      onOpenAutoposterSettings,
      onChartReady,
    ],
  );

  return (
    <div className="flex-1 min-h-0 flex flex-col gap-3 overflow-hidden">
      <KpiGrid lang={lang} kpis={data.kpis} compact />

      <ModularGrid
        layout={layout}
        items={modules}
        editing={layoutEditing}
        fillViewport
        baseRows={19}
        gap={12}
        onChange={onChangeLayout}
        onCommit={onCommitLayout}
      />
    </div>
  );
}
