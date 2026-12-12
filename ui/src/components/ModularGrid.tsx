import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { GripHorizontal } from 'lucide-react';
import {
  GRID_COLS,
  type GridItemLayout,
  clampLayoutItem,
  getLayoutBottomRows,
  resolveCollisions,
} from '../lib/layout';

export interface ModularModuleItem {
  id: string;
  title: string;
  render: () => ReactNode;
}

interface ModularGridProps {
  layout: GridItemLayout[];
  items: ModularModuleItem[];
  editing: boolean;
  cols?: number;
  rowHeight?: number;
  gap?: number;
  fillViewport?: boolean;
  baseRows?: number;
  onChange: (nextLayout: GridItemLayout[]) => void;
  onCommit?: (nextLayout: GridItemLayout[]) => void;
}

type GestureMode = 'drag' | 'resize-r' | 'resize-b' | 'resize-se';

interface ActiveGesture {
  id: string;
  mode: GestureMode;
  startX: number;
  startY: number;
  origin: GridItemLayout;
}

export function ModularGrid({
  layout,
  items,
  editing,
  cols = GRID_COLS,
  rowHeight = 26,
  gap = 14,
  fillViewport = false,
  baseRows = 19,
  onChange,
  onCommit,
}: ModularGridProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const [size, setSize] = useState<{ width: number; height: number }>({
    width: 1200,
    height: fillViewport ? 560 : 0,
  });
  const [gesture, setGesture] = useState<ActiveGesture | null>(null);
  const latestLayoutRef = useRef<GridItemLayout[]>(layout);
  latestLayoutRef.current = layout;

  useEffect(() => {
    const el = containerRef.current;
    if (!el || typeof ResizeObserver === 'undefined') return;

    const updateSize = () => {
      const rect = el.getBoundingClientRect();
      if (rect.width > 0) {
        setSize({ width: rect.width, height: rect.height });
      }
    };
    updateSize();

    const ro = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (!entry) return;
      const { width, height } = entry.contentRect;
      if (width > 0) {
        setSize({ width, height });
      }
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const isNarrowStack = size.width < 760;

  const colWidth = useMemo(
    () => Math.max(10, (size.width - gap * (cols - 1)) / cols),
    [size.width, gap, cols],
  );

  const effectiveRowHeight = useMemo(() => {
    if (!fillViewport || size.height <= 120) return rowHeight;
    return Math.max(12, (size.height - gap * (baseRows - 1)) / baseRows);
  }, [fillViewport, size.height, rowHeight, gap, baseRows]);

  // Bind window pointer events for smooth drag & resize
  useEffect(() => {
    if (!gesture) return;

    const applyPointer = (clientX: number, clientY: number): GridItemLayout[] => {
      const stepX = colWidth + gap;
      const stepY = effectiveRowHeight + gap;
      const dCols = Math.round((clientX - gesture.startX) / stepX);
      const dRows = Math.round((clientY - gesture.startY) / stepY);

      const nextItem: GridItemLayout = { ...gesture.origin };
      if (gesture.mode === 'drag') {
        nextItem.x = gesture.origin.x + dCols;
        nextItem.y = gesture.origin.y + dRows;
      } else {
        if (gesture.mode === 'resize-r' || gesture.mode === 'resize-se') {
          nextItem.w = gesture.origin.w + dCols;
        }
        if (gesture.mode === 'resize-b' || gesture.mode === 'resize-se') {
          nextItem.h = gesture.origin.h + dRows;
        }
      }

      const clamped = clampLayoutItem(nextItem, cols);
      const updated = latestLayoutRef.current.map((it) =>
        it.id === gesture.id ? clamped : it,
      );
      return resolveCollisions(updated, gesture.id, cols);
    };

    const onMove = (e: PointerEvent) => {
      e.preventDefault();
      const next = applyPointer(e.clientX, e.clientY);
      latestLayoutRef.current = next;
      onChange(next);
    };

    const onUp = (e: PointerEvent) => {
      const finalLayout = applyPointer(e.clientX, e.clientY);
      latestLayoutRef.current = finalLayout;
      onChange(finalLayout);
      onCommit?.(finalLayout);
      setGesture(null);
    };

    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
    window.addEventListener('pointercancel', onUp);
    document.body.style.userSelect = 'none';

    return () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
      window.removeEventListener('pointercancel', onUp);
      document.body.style.userSelect = '';
    };
  }, [gesture, colWidth, effectiveRowHeight, gap, cols, onChange, onCommit]);

  const itemMap = useMemo(() => new Map(items.map((m) => [m.id, m])), [items]);
  const orderedLayout = useMemo(
    () =>
      [...layout]
        .filter((l) => itemMap.has(l.id))
        .sort((a, b) => (a.y !== b.y ? a.y - b.y : a.x - b.x)),
    [layout, itemMap],
  );

  const maxRows = getLayoutBottomRows(orderedLayout);
  const canvasHeight = Math.max(
    fillViewport ? size.height : 0,
    maxRows * effectiveRowHeight + Math.max(0, maxRows - 1) * gap,
  );

  const startGesture = (
    e: React.PointerEvent,
    id: string,
    mode: GestureMode,
    origin: GridItemLayout,
  ) => {
    if (!editing || e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    setGesture({
      id,
      mode,
      startX: e.clientX,
      startY: e.clientY,
      origin: { ...origin },
    });
  };

  if (isNarrowStack) {
    return (
      <div
        ref={containerRef}
        className="w-full flex flex-col gap-3.5 pb-4"
      >
        {orderedLayout.map((box) => {
          const mod = itemMap.get(box.id);
          if (!mod) return null;
          return (
            <div key={box.id} className="w-full min-h-[280px]">
              {mod.render()}
            </div>
          );
        })}
      </div>
    );
  }

  return (
    <div
      ref={containerRef}
      className={
        fillViewport
          ? 'relative w-full flex-1 min-h-0 overflow-y-auto overflow-x-hidden ph-scroll'
          : 'relative w-full'
      }
    >
      <div
        className="relative w-full"
        style={{
          height: canvasHeight,
          backgroundImage: editing
            ? `radial-gradient(circle, rgba(94, 234, 212, 0.22) 1px, transparent 1px)`
            : undefined,
          backgroundSize: editing
            ? `${colWidth + gap}px ${effectiveRowHeight + gap}px`
            : undefined,
        }}
      >
        {orderedLayout.map((box) => {
          const mod = itemMap.get(box.id);
          if (!mod) return null;

          const left = box.x * (colWidth + gap);
          const top = box.y * (effectiveRowHeight + gap);
          const width = box.w * colWidth + Math.max(0, box.w - 1) * gap;
          const height = box.h * effectiveRowHeight + Math.max(0, box.h - 1) * gap;
          const isActive = gesture?.id === box.id;

          return (
            <div
              key={box.id}
              data-module-id={box.id}
              style={{
                transform: `translate3d(${left}px, ${top}px, 0)`,
                width,
                height,
              }}
              className={`absolute top-0 left-0 flex flex-col min-w-0 min-h-0 ${
                isActive
                  ? 'z-30 shadow-[0_14px_38px_rgba(0,0,0,0.55)]'
                  : 'z-10 transition-[transform,width,height] duration-150 ease-out'
              } ${
                editing
                  ? 'rounded-2xl ring-1 ring-[#5EEAD4]/45 hover:ring-[#5EEAD4]/80'
                  : ''
              }`}
            >
              {editing && (
                <div
                  onPointerDown={(e) => startGesture(e, box.id, 'drag', box)}
                  className="h-6 px-2.5 shrink-0 flex items-center justify-between gap-2 rounded-t-2xl bg-[#0d192c]/95 border-b border-[#5EEAD4]/30 cursor-grab active:cursor-grabbing select-none"
                >
                  <span className="inline-flex items-center gap-1.5 min-w-0 text-[11px] font-medium text-[#E2E8F0]">
                    <GripHorizontal className="w-3.5 h-3.5 text-[#5EEAD4] shrink-0" />
                    <span className="truncate">{mod.title}</span>
                  </span>
                  <span className="ph-tabular text-[10px] text-[#5EEAD4]/90 shrink-0">
                    {box.w}×{box.h}
                  </span>
                </div>
              )}

              <div className={`flex-1 min-h-0 flex flex-col ${editing ? '[&>.ph-card]:rounded-t-none [&>.ph-card]:border-t-0' : ''}`}>
                {mod.render()}
              </div>

              {editing && (
                <>
                  {/* Right resize handle */}
                  <div
                    onPointerDown={(e) => startGesture(e, box.id, 'resize-r', box)}
                    className="absolute right-0 top-6 bottom-4 w-2 cursor-ew-resize group z-20"
                  >
                    <div className="mx-auto mt-[35%] h-8 w-0.5 rounded-full bg-[#5EEAD4]/35 group-hover:bg-[#5EEAD4]" />
                  </div>

                  {/* Bottom resize handle */}
                  <div
                    onPointerDown={(e) => startGesture(e, box.id, 'resize-b', box)}
                    className="absolute bottom-0 left-4 right-5 h-2 cursor-ns-resize group z-20 flex items-center justify-center"
                  >
                    <div className="h-0.5 w-10 rounded-full bg-[#5EEAD4]/35 group-hover:bg-[#5EEAD4]" />
                  </div>

                  {/* Bottom-right diagonal corner resize grip */}
                  <div
                    onPointerDown={(e) => startGesture(e, box.id, 'resize-se', box)}
                    className="absolute bottom-0.5 right-0.5 w-5 h-5 cursor-nwse-resize z-30 flex items-end justify-end p-1 group"
                  >
                    <svg
                      width="10"
                      height="10"
                      viewBox="0 0 10 10"
                      className="text-[#5EEAD4]/75 group-hover:text-[#5EEAD4]"
                      aria-hidden="true"
                    >
                      <path
                        d="M2 9L9 2M5.5 9L9 5.5"
                        stroke="currentColor"
                        strokeWidth="1.6"
                        strokeLinecap="round"
                      />
                    </svg>
                  </div>
                </>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}
