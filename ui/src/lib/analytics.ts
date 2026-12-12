import type { BestHourSlot, DailyPoint, ThreadsPostItem } from '../types';

export function computeMedian(values: number[]): number {
  const clean = values.filter((v) => Number.isFinite(v)).sort((a, b) => a - b);
  if (clean.length === 0) return 0;
  const mid = Math.floor(clean.length / 2);
  return clean.length % 2 === 1 ? clean[mid] : (clean[mid - 1] + clean[mid]) / 2;
}

export function computeDeltaPct(current: number, previous: number): number | null {
  if (!Number.isFinite(previous) || previous <= 0) return null;
  return Number((((current - previous) / previous) * 100).toFixed(1));
}

export function computeRollingAverage(values: number[], windowSize = 7): number[] {
  return values.map((_, idx) => {
    const start = Math.max(0, idx - windowSize + 1);
    const slice = values.slice(start, idx + 1);
    const sum = slice.reduce((acc, v) => acc + v, 0);
    return Number((sum / slice.length).toFixed(1));
  });
}

export function classifyPostPerformance(
  views: number,
  medianViews: number,
): ThreadsPostItem['status'] {
  if (medianViews <= 0) return 'normal';
  if (views >= medianViews * 2) return 'viral';
  if (views < medianViews * 0.7) return 'below';
  return 'normal';
}

export function computeBestPostingHours(posts: ThreadsPostItem[]): BestHourSlot[] {
  const buckets = new Map<number, number[]>();
  for (const post of posts) {
    const dt = new Date(post.published_at);
    if (Number.isNaN(dt.getTime())) continue;
    const h = dt.getHours();
    const arr = buckets.get(h) ?? [];
    arr.push(post.views);
    buckets.set(h, arr);
  }
  const slots: BestHourSlot[] = [];
  for (const [hour, viewsList] of buckets.entries()) {
    const count = viewsList.length;
    slots.push({
      hour,
      label: `${String(hour).padStart(2, '0')}:00`,
      median_views: Math.round(computeMedian(viewsList)),
      post_count: count,
      confidence: count >= 5 ? 'high' : count >= 2 ? 'medium' : 'low',
    });
  }
  return slots.sort((a, b) => b.median_views - a.median_views).slice(0, 3);
}

export function sliceSeriesToIndex(series: DailyPoint[], endIndex: number): DailyPoint[] {
  if (series.length === 0) return [];
  const clamped = Math.max(1, Math.min(series.length, endIndex));
  return series.slice(0, clamped);
}

export function isRepackageCandidate(
  views: number,
  medianViews: number,
  publishedAt: string,
  now: Date = new Date(),
): boolean {
  if (medianViews <= 0 || views < medianViews * 2.5) return false;
  const ts = Date.parse(publishedAt.slice(0, 10));
  if (Number.isNaN(ts)) return false;
  const ageDays = (now.getTime() - ts) / 86_400_000;
  return ageDays >= 5;
}

export function hasCooldownWarning(posts: ThreadsPostItem[], medianViews: number): boolean {
  if (medianViews <= 0 || posts.length < 3) return false;
  const ordered = [...posts].sort((a, b) => b.published_at.localeCompare(a.published_at));
  return ordered.slice(0, 3).every((p) => p.views < medianViews);
}

export function computeDensityPer1k(count: number, views: number): number {
  if (!Number.isFinite(views) || views <= 0) return 0;
  return Number(((count / views) * 1000).toFixed(1));
}
