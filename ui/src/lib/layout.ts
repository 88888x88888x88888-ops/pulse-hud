export const GRID_COLS = 24;

export interface GridItemLayout {
  id: string;
  x: number;
  y: number;
  w: number;
  h: number;
  minW?: number;
  minH?: number;
  maxW?: number;
  maxH?: number;
}

export interface SavedLayouts {
  hud?: GridItemLayout[];
  analytics?: GridItemLayout[];
}

export const DEFAULT_HUD_LAYOUT: GridItemLayout[] = [
  { id: 'trend', x: 0, y: 0, w: 8, h: 19, minW: 5, minH: 8 },
  { id: 'donut', x: 8, y: 0, w: 8, h: 9, minW: 5, minH: 6 },
  { id: 'autoposter', x: 8, y: 9, w: 8, h: 10, minW: 5, minH: 6 },
  { id: 'votby', x: 16, y: 0, w: 8, h: 19, minW: 5, minH: 8 },
];

export const DEFAULT_ANALYTICS_LAYOUT: GridItemLayout[] = [
  { id: 'trend', x: 0, y: 0, w: 8, h: 11, minW: 5, minH: 7 },
  { id: 'donut', x: 8, y: 0, w: 8, h: 11, minW: 5, minH: 7 },
  { id: 'votby', x: 16, y: 0, w: 8, h: 11, minW: 5, minH: 7 },
  { id: 'releases', x: 0, y: 11, w: 9, h: 12, minW: 5, minH: 7 },
  { id: 'threads', x: 9, y: 11, w: 8, h: 12, minW: 5, minH: 7 },
  { id: 'donations', x: 17, y: 11, w: 7, h: 12, minW: 5, minH: 7 },
  { id: 'autoposter', x: 0, y: 23, w: 12, h: 11, minW: 6, minH: 7 },
];

export function clampLayoutItem(
  item: GridItemLayout,
  cols: number = GRID_COLS,
): GridItemLayout {
  const safeCols = Math.max(4, Math.round(cols));
  const minW = Math.min(safeCols, Math.max(2, Math.round(item.minW ?? 4)));
  const maxW = Math.min(safeCols, Math.max(minW, Math.round(item.maxW ?? safeCols)));
  const minH = Math.max(4, Math.round(item.minH ?? 5));
  const maxH = Math.max(minH, Math.round(item.maxH ?? 48));

  const w = Math.min(maxW, Math.max(minW, Math.round(item.w)));
  const h = Math.min(maxH, Math.max(minH, Math.round(item.h)));
  const x = Math.min(safeCols - w, Math.max(0, Math.round(item.x)));
  const y = Math.max(0, Math.round(item.y));

  return {
    ...item,
    x,
    y,
    w,
    h,
    minW,
    minH,
  };
}

export function itemsOverlap(a: GridItemLayout, b: GridItemLayout): boolean {
  if (a.id === b.id) return false;
  return (
    a.x < b.x + b.w &&
    a.x + a.w > b.x &&
    a.y < b.y + b.h &&
    a.y + a.h > b.y
  );
}

export function resolveCollisions(
  items: readonly GridItemLayout[],
  activeId: string,
  cols: number = GRID_COLS,
): GridItemLayout[] {
  const clamped = items.map((it) => clampLayoutItem(it, cols));
  const anchor = clamped.find((it) => it.id === activeId);
  if (!anchor) {
    return clamped;
  }

  const others = clamped
    .filter((it) => it.id !== activeId)
    .sort((a, b) => (a.y !== b.y ? a.y - b.y : a.x - b.x));

  const placed: GridItemLayout[] = [anchor];

  for (const current of others) {
    let candidate = { ...current };
    let guard = 0;
    while (guard < 200) {
      const blockers = placed.filter((p) => itemsOverlap(candidate, p));
      if (blockers.length === 0) break;
      const nextY = Math.max(...blockers.map((b) => b.y + b.h));
      candidate = { ...candidate, y: nextY };
      guard += 1;
    }
    placed.push(candidate);
  }

  const byId = new Map(placed.map((it) => [it.id, it]));
  return clamped.map((it) => byId.get(it.id) ?? it);
}

export function mergeWithDefaults(
  saved: readonly GridItemLayout[] | undefined,
  defaults: readonly GridItemLayout[],
  cols: number = GRID_COLS,
): GridItemLayout[] {
  const savedMap = new Map((saved ?? []).map((item) => [item.id, item]));
  const merged = defaults.map((def) => {
    const found = savedMap.get(def.id);
    if (!found) return clampLayoutItem(def, cols);
    return clampLayoutItem(
      {
        ...def,
        x: found.x,
        y: found.y,
        w: found.w,
        h: found.h,
      },
      cols,
    );
  });

  // Pass through collision resolver deterministically so no saved pair overlaps
  let resolved = merged;
  for (const item of merged) {
    resolved = resolveCollisions(resolved, item.id, cols);
  }
  return resolved;
}

function isValidRawItem(v: unknown): v is GridItemLayout {
  if (!v || typeof v !== 'object') return false;
  const obj = v as Record<string, unknown>;
  return (
    typeof obj.id === 'string' &&
    typeof obj.x === 'number' &&
    Number.isFinite(obj.x) &&
    typeof obj.y === 'number' &&
    Number.isFinite(obj.y) &&
    typeof obj.w === 'number' &&
    Number.isFinite(obj.w) &&
    typeof obj.h === 'number' &&
    Number.isFinite(obj.h)
  );
}

export function parseSavedLayouts(raw: string | null | undefined): SavedLayouts {
  if (!raw || !raw.trim()) return {};
  try {
    const parsed = JSON.parse(raw) as Record<string, unknown>;
    if (!parsed || typeof parsed !== 'object') return {};
    const result: SavedLayouts = {};
    if (Array.isArray(parsed.hud)) {
      const items = parsed.hud.filter(isValidRawItem);
      if (items.length > 0) result.hud = items;
    }
    if (Array.isArray(parsed.analytics)) {
      const items = parsed.analytics.filter(isValidRawItem);
      if (items.length > 0) result.analytics = items;
    }
    return result;
  } catch {
    return {};
  }
}

export function getLayoutBottomRows(items: readonly GridItemLayout[]): number {
  if (items.length === 0) return 1;
  return Math.max(1, ...items.map((it) => it.y + it.h));
}
