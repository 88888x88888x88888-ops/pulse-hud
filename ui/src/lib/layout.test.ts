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
  it('defines non-overlapping defaults for HUD and analytics including autoposter', () => {
    expect(DEFAULT_HUD_LAYOUT.map((i) => i.id)).toEqual(['trend', 'donut', 'autoposter', 'votby']);
    expect(getLayoutBottomRows(DEFAULT_HUD_LAYOUT)).toBe(19);
    for (let i = 0; i < DEFAULT_HUD_LAYOUT.length; i += 1) {
      for (let j = i + 1; j < DEFAULT_HUD_LAYOUT.length; j += 1) {
        expect(itemsOverlap(DEFAULT_HUD_LAYOUT[i], DEFAULT_HUD_LAYOUT[j])).toBe(false);
      }
    }

    const row1 = DEFAULT_ANALYTICS_LAYOUT.slice(0, 3);
    expect(row1.map((i) => i.id)).toEqual(['trend', 'donut', 'votby']);
    expect(row1.reduce((acc, i) => acc + i.w, 0)).toBe(GRID_COLS);
    expect(DEFAULT_ANALYTICS_LAYOUT.some((i) => i.id === 'autoposter')).toBe(true);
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
    expect(merged).toHaveLength(4);
    for (let i = 0; i < merged.length; i += 1) {
      for (let j = i + 1; j < merged.length; j += 1) {
        expect(itemsOverlap(merged[i], merged[j])).toBe(false);
      }
    }
    expect(getLayoutBottomRows(merged)).toBeGreaterThanOrEqual(19);
  });

  it('appends autoposter card cleanly to legacy 3-card saved HUD layout without overlap', () => {
    const legacyHud = [
      { id: 'trend', x: 0, y: 0, w: 8, h: 19 },
      { id: 'donut', x: 8, y: 0, w: 8, h: 19 },
      { id: 'votby', x: 16, y: 0, w: 8, h: 19 },
    ];
    const merged = mergeWithDefaults(legacyHud, DEFAULT_HUD_LAYOUT);
    expect(merged.map((i) => i.id)).toEqual(['trend', 'donut', 'autoposter', 'votby']);
    for (let i = 0; i < merged.length; i += 1) {
      for (let j = i + 1; j < merged.length; j += 1) {
        expect(itemsOverlap(merged[i], merged[j])).toBe(false);
      }
    }
  });
});
