import { Pause, Play, RotateCcw } from 'lucide-react';
import { COPY } from '../lib/i18n';
import type { DailyPoint, Lang } from '../types';

interface TimelineScrubberProps {
  lang: Lang;
  series: DailyPoint[];
  scrubberEnd: number;
  playing: boolean;
  onTogglePlay: () => void;
  onChangeEnd: (idx: number) => void;
  onReset: () => void;
}

export function TimelineScrubber({
  lang,
  series,
  scrubberEnd,
  playing,
  onTogglePlay,
  onChangeEnd,
  onReset,
}: TimelineScrubberProps) {
  const t = COPY[lang];
  if (series.length < 2) return null;

  const firstDate = series[0]?.date ?? '';
  const currentIdx = Math.max(1, Math.min(series.length, scrubberEnd));
  const currentDate = series[currentIdx - 1]?.date ?? firstDate;
  const isTrimmed = currentIdx < series.length;

  return (
    <div className="ph-card px-3.5 py-2.5 rounded-2xl flex items-center gap-3.5">
      <button
        type="button"
        onClick={onTogglePlay}
        className="h-8 px-4 rounded-full bg-[#5EEAD4] hover:bg-[#4ad8c1] text-[#06131a] font-semibold text-xs inline-flex items-center gap-1.5 whitespace-nowrap cursor-pointer shrink-0 transition-transform active:scale-95"
      >
        {playing ? <Pause className="w-3.5 h-3.5" /> : <Play className="w-3.5 h-3.5 fill-current" />}
        {playing ? t.pauseTimeline : t.playTimeline}
      </button>

      <span className="ph-tabular text-xs text-[#D6DFEC] whitespace-nowrap shrink-0 min-w-[140px]">
        {firstDate} — {currentDate}
      </span>

      <input
        type="range"
        min={2}
        max={series.length}
        value={currentIdx}
        onChange={(e) => onChangeEnd(Number(e.target.value))}
        className="ph-range flex-1"
        aria-label={t.playTimeline}
      />

      {isTrimmed && (
        <button
          type="button"
          onClick={onReset}
          className="h-7 px-2.5 rounded-full bg-white/[0.06] hover:bg-white/[0.12] border border-white/10 text-[11px] text-[#D6DFEC] inline-flex items-center gap-1 whitespace-nowrap cursor-pointer shrink-0"
        >
          <RotateCcw className="w-3 h-3" />
          {t.resetTimeline}
        </button>
      )}
    </div>
  );
}
