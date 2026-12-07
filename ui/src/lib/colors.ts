import type { RepoSummary } from '../types';

export const PROJECT_COLORS = [
  '#5EEAD4',
  '#F6AD55',
  '#A78BFA',
  '#38BDF8',
  '#34D399',
  '#FB7185',
  '#FACC15',
  '#60A5FA',
];

export const THREADS_COLOR = '#F472B6';

export function buildRepoColorMap(repos: RepoSummary[]): {
  orderedRepos: RepoSummary[];
  colorByRepo: Record<string, string>;
} {
  const orderedRepos = [...repos]
    .filter((r) => r.total_downloads > 0)
    .sort((a, b) => b.total_downloads - a.total_downloads);

  const colorByRepo: Record<string, string> = {};
  orderedRepos.forEach((r, idx) => {
    colorByRepo[r.name] = PROJECT_COLORS[idx % PROJECT_COLORS.length];
  });

  return { orderedRepos, colorByRepo };
}

export function hexToRgba(hex: string, alpha: number): string {
  const clean = hex.replace('#', '');
  if (clean.length !== 6) {
    return `rgba(94, 234, 212, ${alpha})`;
  }
  const r = parseInt(clean.slice(0, 2), 16);
  const g = parseInt(clean.slice(2, 4), 16);
  const b = parseInt(clean.slice(4, 6), 16);
  if (Number.isNaN(r) || Number.isNaN(g) || Number.isNaN(b)) {
    return `rgba(94, 234, 212, ${alpha})`;
  }
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}
