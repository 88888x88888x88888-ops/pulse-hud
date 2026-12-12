import { describe, expect, it } from 'vitest';
import {
  classifyPostPerformance,
  computeBestPostingHours,
  computeDeltaPct,
  computeDensityPer1k,
  computeMedian,
  computeRollingAverage,
  hasCooldownWarning,
  isRepackageCandidate,
  sliceSeriesToIndex,
} from './analytics';
import type { DailyPoint, ThreadsPostItem } from '../types';

describe('analytics helpers', () => {
  it('computes median accurately for odd and even arrays', () => {
    expect(computeMedian([])).toBe(0);
    expect(computeMedian([10, 50, 20])).toBe(20);
    expect(computeMedian([10, 20, 30, 40])).toBe(25);
  });

  it('computes percentage delta safely against zero previous', () => {
    expect(computeDeltaPct(100, 0)).toBeNull();
    expect(computeDeltaPct(150, 100)).toBe(50);
    expect(computeDeltaPct(80, 100)).toBe(-20);
  });

  it('calculates 7-day rolling average cleanly', () => {
    const avg = computeRollingAverage([10, 20, 30, 40], 3);
    expect(avg).toEqual([10, 15, 20, 30]);
  });

  it('classifies viral, normal, and below-median posts', () => {
    expect(classifyPostPerformance(2500, 1000)).toBe('viral');
    expect(classifyPostPerformance(1100, 1000)).toBe('normal');
    expect(classifyPostPerformance(500, 1000)).toBe('below');
  });

  it('ranks best posting hours by median views', () => {
    const mk = (id: string, hour: string, views: number): ThreadsPostItem => ({
      id,
      permalink: `https://www.threads.com/post/${id}`,
      text: id,
      published_at: `2026-12-01T${hour}:15:00Z`,
      views,
      likes: 10,
      replies: 2,
      reposts: 1,
      quotes: 0,
      shares: 1,
      eng_rate: 1.5,
      status: 'normal',
    });
    const slots = computeBestPostingHours([
      mk('1', '18', 2000),
      mk('2', '18', 2400),
      mk('3', '10', 400),
    ]);
    expect(slots[0].post_count).toBe(2);
    expect(slots[0].confidence).toBe('medium');
    expect(slots[0].median_views).toBe(2200);
  });

  it('slices timeline scrubber range safely', () => {
    const pts = [{ date: '2026-12-01' }, { date: '2026-12-02' }, { date: '2026-12-03' }] as DailyPoint[];
    expect(sliceSeriesToIndex(pts, 2)).toHaveLength(2);
    expect(sliceSeriesToIndex(pts, 99)).toHaveLength(3);
  });

  it('detects repackage candidates (>=2.5x median & >=5d old) and 3-post cooldown warning', () => {
    const now = new Date('2026-12-12T12:00:00Z');
    expect(isRepackageCandidate(2600, 1000, '2026-12-06T10:00:00Z', now)).toBe(true);
    expect(isRepackageCandidate(2600, 1000, '2026-12-10T10:00:00Z', now)).toBe(false);
    expect(isRepackageCandidate(2000, 1000, '2026-12-01T10:00:00Z', now)).toBe(false);

    const mkPost = (id: string, dt: string, views: number): ThreadsPostItem => ({
      id,
      permalink: '',
      text: id,
      published_at: dt,
      views,
      likes: 0,
      replies: 0,
      reposts: 0,
      quotes: 0,
      shares: 0,
      eng_rate: 0,
      status: 'below',
    });
    expect(
      hasCooldownWarning(
        [
          mkPost('a', '2026-12-12T10:00:00Z', 400),
          mkPost('b', '2026-12-11T10:00:00Z', 700),
          mkPost('c', '2026-12-10T10:00:00Z', 900),
          mkPost('d', '2026-12-01T10:00:00Z', 3000),
        ],
        1000,
      ),
    ).toBe(true);
    expect(
      hasCooldownWarning(
        [
          mkPost('a', '2026-12-12T10:00:00Z', 1200),
          mkPost('b', '2026-12-11T10:00:00Z', 700),
          mkPost('c', '2026-12-10T10:00:00Z', 900),
        ],
        1000,
      ),
    ).toBe(false);
    expect(computeDensityPer1k(25, 10000)).toBe(2.5);
  });
});
