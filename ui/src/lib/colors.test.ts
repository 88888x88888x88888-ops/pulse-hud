import { describe, expect, it } from 'vitest';
import { PROJECT_COLORS, THREADS_COLOR, buildRepoColorMap, hexToRgba } from './colors';
import type { RepoSummary } from '../types';

function makeRepo(name: string, total_downloads: number): RepoSummary {
  return {
    name,
    full_name: `demo/${name}`,
    stars: 0,
    forks: 0,
    open_issues: 0,
    total_downloads,
    views_total: 0,
    views_uniques: 0,
    clones_total: 0,
    latest_tag: 'v1.0.0',
    latest_published_at: '',
    releases: [],
    referrers: [],
  };
}

describe('colors helpers', () => {
  it('assigns deterministic colors sorted descending by downloads', () => {
    const repos = [
      makeRepo('alpha', 10),
      makeRepo('beta', 50),
      makeRepo('zero', 0),
      makeRepo('gamma', 30),
    ];
    const { orderedRepos, colorByRepo } = buildRepoColorMap(repos);
    expect(orderedRepos.map((r) => r.name)).toEqual(['beta', 'gamma', 'alpha']);
    expect(colorByRepo.beta).toBe(PROJECT_COLORS[0]);
    expect(colorByRepo.gamma).toBe(PROJECT_COLORS[1]);
    expect(colorByRepo.alpha).toBe(PROJECT_COLORS[2]);
    expect(colorByRepo.zero).toBeUndefined();
  });

  it('wraps palette colors when more than 8 projects have downloads', () => {
    const repos = Array.from({ length: 9 }, (_, i) => makeRepo(`r${i}`, 100 - i));
    const { colorByRepo } = buildRepoColorMap(repos);
    expect(PROJECT_COLORS.length).toBe(8);
    expect(colorByRepo.r8).toBe(PROJECT_COLORS[0]);
    expect(PROJECT_COLORS.includes(THREADS_COLOR)).toBe(false);
  });

  it('converts 6-digit hex colors to rgba safely', () => {
    expect(hexToRgba('#5EEAD4', 0.25)).toBe('rgba(94, 234, 212, 0.25)');
    expect(hexToRgba('invalid', 0.5)).toBe('rgba(94, 234, 212, 0.5)');
  });
});
