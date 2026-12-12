import { useCallback, useEffect, useRef, useState } from 'react';
import type { AppConfigDto, DashboardResponse, MonitorInfo, Period } from '../types';

export function useDashboard(period: Period, selectedRepo: string, lang: string) {
  const [data, setData] = useState<DashboardResponse | null>(null);
  const [config, setConfig] = useState<AppConfigDto | null>(null);
  const [monitors, setMonitors] = useState<MonitorInfo[]>([]);
  const [manualRefreshing, setManualRefreshing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const revisionRef = useRef<number>(0);

  const fetchConfigAndMonitors = useCallback(async () => {
    try {
      const [cfgRes, monRes] = await Promise.all([fetch('/api/config'), fetch('/api/monitors')]);
      if (cfgRes.ok) {
        const cfg: AppConfigDto = await cfgRes.json();
        setConfig(cfg);
      }
      if (monRes.ok) {
        const mons: MonitorInfo[] = await monRes.json();
        setMonitors(mons);
      }
    } catch {
      // keep existing state on transient offline tick
    }
  }, []);

  const fetchDashboard = useCallback(async () => {
    try {
      const url = `/api/dashboard?period=${encodeURIComponent(period)}&repo=${encodeURIComponent(selectedRepo)}&lang=${encodeURIComponent(lang)}`;
      const res = await fetch(url);
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const json: DashboardResponse = await res.json();
      revisionRef.current = json.revision;
      setData(json);
      setError(null);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Connection error');
    }
  }, [period, selectedRepo, lang]);

  // Initial load + reload when period or selected repo changes
  useEffect(() => {
    void fetchConfigAndMonitors();
    void fetchDashboard();
  }, [fetchConfigAndMonitors, fetchDashboard]);

  // Silent background poll: check lightweight /api/revision every 15s and only pull payload when changed
  useEffect(() => {
    const id = window.setInterval(async () => {
      try {
        const revRes = await fetch('/api/revision');
        if (!revRes.ok) return;
        const { revision } = (await revRes.json()) as { revision: number };
        if (revision !== revisionRef.current) {
          await fetchDashboard();
          await fetchConfigAndMonitors();
        }
      } catch {
        // silent background check never surfaces transient noise
      }
    }, 15_000);
    return () => window.clearInterval(id);
  }, [fetchDashboard, fetchConfigAndMonitors]);

  const triggerManualRefresh = useCallback(
    async (source: 'all' | 'github' | 'threads' | 'yoomoney' | 'votby' | 'autoposter' = 'all') => {
      setManualRefreshing(true);
      try {
        await fetch('/api/refresh', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ source }),
        });
        await new Promise((r) => setTimeout(r, 700));
        await fetchDashboard();
        await fetchConfigAndMonitors();
      } finally {
        setManualRefreshing(false);
      }
    },
    [fetchDashboard, fetchConfigAndMonitors],
  );

  const saveConfig = useCallback(
    async (patch: Record<string, unknown>) => {
      const res = await fetch('/api/config', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(patch),
      });
      if (!res.ok) throw new Error(`Save failed: ${res.status}`);
      const updated: AppConfigDto = await res.json();
      setConfig(updated);
      await fetchDashboard();
      return updated;
    },
    [fetchDashboard],
  );

  return {
    data,
    config,
    monitors,
    manualRefreshing,
    error,
    triggerManualRefresh,
    saveConfig,
    refetchMonitors: fetchConfigAndMonitors,
  };
}
