import { describe, expect, it } from 'vitest';
import {
  DEFAULT_ANALYTICS_LAYOUT,
  DEFAULT_HUD_LAYOUT,
  GRID_COLS,
  clampLayoutItem,
  getLayoutBottomRows,
  itemsOverlap,
  mergeWithDefaults,
  parseSavedLayouts,
  resolveCollisions,
} from './layout';

describe('modular dashboard layout engine', () => {
  it('defines non-overlapping 3-column defaults for HUD and analytics row 1', () => {
    expect(DEFAULT_HUD_LAYOUT.map((i) => i.id)).toEqual(['trend', 'donut', 'votby']);
    expect(DEFAULT_HUD_LAYOUT.reduce((acc, i) => acc + i.w, 0)).toBe(GRID_COLS);
    for (let i = 0; i < DEFAULT_HUD_LAYOUT.length; i += 1) {
      for (let j = i + 1; j < DEFAULT_HUD_LAYOUT.length; j += 1) {
        expect(itemsOverlap(DEFAULT_HUD_LAYOUT[i], DEFAULT_HUD_LAYOUT[j])).toBe(false);
      }
    }

    const row1 = DEFAULT_ANALYTICS_LAYOUT.slice(0, 3);
    expect(row1.map((i) => i.id)).toEqual(['trend', 'donut', 'votby']);
    expect(row1.reduce((acc, i) => acc + i.w, 0)).toBe(GRID_COLS);
    for (let i = 0; i < DEFAULT_ANALYTICS_LAYOUT.length; i += 1) {
      for (let j = i + 1; j < DEFAULT_ANALYTICS_LAYOUT.length; j += 1) {
        expect(itemsOverlap(DEFAULT_ANALYTICS_LAYOUT[i], DEFAULT_ANALYTICS_LAYOUT[j])).toBe(false);
      }
    }
  });

  it('clamps coordinates and size bounds without mutating input', () => {
    const input = { id: 'trend', x: 22, y: -4, w: 30, h: 2, minW: 5, minH: 8 };
    const snapshot = { ...input };
    const clamped = clampLayoutItem(input, 24);

    expect(input).toEqual(snapshot);
    expect(clamped.w).toBe(24);
    expect(clamped.x).toBe(0);
    expect(clamped.y).toBe(0);
    expect(clamped.h).toBe(8);
  });

  it('pushes colliding cards below active item deterministically without mutation', () => {
    const items = [
      { id: 'trend', x: 0, y: 0, w: 12, h: 10, minW: 5, minH: 6 },
      { id: 'donut', x: 8, y: 0, w: 8, h: 10, minW: 5, minH: 6 },
      { id: 'votby', x: 16, y: 0, w: 8, h: 10, minW: 5, minH: 6 },
    ];
    const resolved = resolveCollisions(items, 'trend');

    const trend = resolved.find((i) => i.id === 'trend')!;
    const donut = resolved.find((i) => i.id === 'donut')!;
    const votby = resolved.find((i) => i.id === 'votby')!;

    expect(trend).toMatchObject({ x: 0, y: 0, w: 12, h: 10 });
    expect(donut.y).toBe(10);
    expect(votby.y).toBe(0);
    expect(items[1].y).toBe(0);
  });

  it('merges partial saved items with defaults and parses JSON safely', () => {
    const raw = JSON.stringify({
      hud: [{ id: 'votby', x: 0, y: 0, w: 10, h: 19 }],
    });
    const parsed = parseSavedLayouts(raw);
    expect(parsed.hud).toHaveLength(1);
    expect(parseSavedLayouts('{bad-json')).toEqual({});

    const merged = mergeWithDefaults(parsed.hud, DEFAULT_HUD_LAYOUT);
    expect(merged).toHaveLength(3);
    for (let i = 0; i < merged.length; i += 1) {
      for (let j = i + 1; j < merged.length; j += 1) {
        expect(itemsOverlap(merged[i], merged[j])).toBe(false);
      }
    }
    expect(getLayoutBottomRows(merged)).toBeGreaterThanOrEqual(19);
  });
});
