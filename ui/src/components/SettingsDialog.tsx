import { useEffect, useState } from 'react';
import * as Dialog from '@radix-ui/react-dialog';
import * as Switch from '@radix-ui/react-switch';
import {
  CalendarClock,
  Check,
  Copy,
  Download,
  ExternalLink,
  FolderOpen,
  Github,
  HeartHandshake,
  Info,
  Lightbulb,
  MessageSquare,
  Monitor,
  RefreshCw,
  X,
} from 'lucide-react';
import { COPY } from '../lib/i18n';
import { postWindowAction } from '../lib/utils';
import type { AppConfigDto, Lang, MonitorInfo, ViewMode } from '../types';

interface SettingsDialogProps {
  open: boolean;
  initialTab: string;
  lang: Lang;
  appVersion?: string;
  config: AppConfigDto | null;
  monitors: MonitorInfo[];
  onOpenChange: (open: boolean) => void;
  onSaveConfig: (patch: Record<string, unknown>) => Promise<AppConfigDto>;
}

type TabId = 'general' | 'github' | 'threads' | 'yoomoney' | 'votby' | 'autoposter' | 'updates' | 'about';

function ToggleRow({
  label,
  desc,
  checked,
  onCheckedChange,
}: {
  label: string;
  desc?: string;
  checked: boolean;
  onCheckedChange: (v: boolean) => void;
}) {
  return (
    <div className="py-3 flex items-center justify-between gap-4 border-b border-white/8">
      <div className="min-w-0">
        <div className="text-sm font-medium text-[#F4F7FB]">{label}</div>
        {desc && <div className="text-xs text-[#96A6BD] mt-0.5 leading-relaxed">{desc}</div>}
      </div>
      <Switch.Root
        checked={checked}
        onCheckedChange={onCheckedChange}
        className="w-10 h-6 rounded-full bg-white/15 data-[state=checked]:bg-[#22C55E] relative transition-colors cursor-pointer shrink-0"
      >
        <Switch.Thumb className="block w-4 h-4 bg-white rounded-full transition-transform translate-x-1 data-[state=checked]:translate-x-5" />
      </Switch.Root>
    </div>
  );
}

export function SettingsDialog({
  open,
  initialTab,
  lang,
  appVersion,
  config,
  monitors,
  onOpenChange,
  onSaveConfig,
}: SettingsDialogProps) {
  const t = COPY[lang];
  const [tab, setTab] = useState<TabId>('general');
  const [saving, setSaving] = useState(false);
  const [savedToast, setSavedToast] = useState(false);
  const [copiedToken, setCopiedToken] = useState(false);

  // Local editable draft
  const [draftLang, setDraftLang] = useState<Lang>(lang);
  const [autostart, setAutostart] = useState(false);
  const [defaultMonitor, setDefaultMonitor] = useState(0);
  const [defaultView, setDefaultView] = useState<ViewMode>('analytics');
  const [fullscreenOnStart, setFullscreenOnStart] = useState(false);
  const [alwaysOnTop, setAlwaysOnTop] = useState(false);
  const [lanAccess, setLanAccess] = useState(true);
  const [demoMode, setDemoMode] = useState(false);

  const [ghUser, setGhUser] = useState('');
  const [ghFilter, setGhFilter] = useState('');
  const [ghToken, setGhToken] = useState('');
  const [ghInterval, setGhInterval] = useState(5);

  const [threadsMode, setThreadsMode] = useState<'extension' | 'api' | 'both'>('both');
  const [threadsUserId, setThreadsUserId] = useState('');
  const [threadsToken, setThreadsToken] = useState('');
  const [threadsInterval, setThreadsInterval] = useState(15);

  const [ymMode, setYmMode] = useState<'oauth' | 'fundraise' | 'both'>('both');
  const [ymToken, setYmToken] = useState('');
  const [ymLabel, setYmLabel] = useState('');
  const [ymFundraiseUrl, setYmFundraiseUrl] = useState('');
  const [ymInterval, setYmInterval] = useState(3);
  const [ymNotify, setYmNotify] = useState(true);

  const [votbyProfile, setVotbyProfile] = useState('');
  const [votbyInterval, setVotbyInterval] = useState(15);

  const [apRepo, setApRepo] = useState('');
  const [apDir, setApDir] = useState('');
  const [apInterval, setApInterval] = useState(5);

  // YooMoney OAuth token wizard state (kept strictly local in UI until exchanged)
  const [ymClientId, setYmClientId] = useState('');
  const [ymClientSecret, setYmClientSecret] = useState('');
  const [ymRedirectUri, setYmRedirectUri] = useState('');
  const [ymAuthCodeOrUrl, setYmAuthCodeOrUrl] = useState('');
  const [ymWizardStatus, setYmWizardStatus] = useState<{ ok?: boolean; msg?: string; busy?: boolean }>({});

  const [updateInfo, setUpdateInfo] = useState<{
    checking: boolean;
    available?: boolean;
    latest?: string;
    message?: string;
    download_url?: string;
  }>({ checking: false });

  useEffect(() => {
    if (initialTab) setTab(initialTab as TabId);
  }, [initialTab, open]);

  useEffect(() => {
    if (!config || !open) return;
    setDraftLang(config.lang);
    setAutostart(config.autostart);
    setDefaultMonitor(config.default_monitor);
    setDefaultView(config.default_view);
    setFullscreenOnStart(config.fullscreen_on_start);
    setAlwaysOnTop(config.always_on_top);
    setLanAccess(config.lan_access);
    setDemoMode(config.demo_mode);

    setGhUser(config.github_username);
    setGhFilter(config.github_repos_filter);
    setGhToken('');
    setGhInterval(config.github_interval_mins);

    setThreadsMode(config.threads_mode);
    setThreadsUserId(config.threads_user_id);
    setThreadsToken('');
    setThreadsInterval(config.threads_interval_mins);

    setYmMode(config.yoomoney_mode);
    setYmToken('');
    setYmLabel(config.yoomoney_label);
    setYmFundraiseUrl(config.yoomoney_fundraise_url);
    setYmInterval(config.yoomoney_interval_mins);
    setYmNotify(config.yoomoney_notify_tray);

    setVotbyProfile(config.votby_profile || '');
    setVotbyInterval(config.votby_interval_mins || 15);

    setApRepo(config.autoposter_repo || '');
    setApDir(config.autoposter_dir || '');
    setApInterval(config.autoposter_interval_mins || 5);
  }, [config, open]);

  const handleSave = async () => {
    setSaving(true);
    try {
      const patch: Record<string, unknown> = {
        lang: draftLang,
        autostart,
        default_monitor: defaultMonitor,
        default_view: defaultView,
        fullscreen_on_start: fullscreenOnStart,
        always_on_top: alwaysOnTop,
        lan_access: lanAccess,
        demo_mode: demoMode,
        github_username: ghUser.trim(),
        github_repos_filter: ghFilter.trim(),
        github_interval_mins: Math.max(1, Number(ghInterval) || 5),
        threads_mode: threadsMode,
        threads_user_id: threadsUserId.trim(),
        threads_interval_mins: Math.max(1, Number(threadsInterval) || 15),
        yoomoney_mode: ymMode,
        yoomoney_label: ymLabel.trim(),
        yoomoney_fundraise_url: ymFundraiseUrl.trim(),
        yoomoney_interval_mins: Math.max(1, Number(ymInterval) || 3),
        yoomoney_notify_tray: ymNotify,
        votby_profile: votbyProfile.trim(),
        votby_interval_mins: Math.max(1, Number(votbyInterval) || 15),
        autoposter_repo: apRepo.trim(),
        autoposter_dir: apDir.trim(),
        autoposter_interval_mins: Math.max(1, Number(apInterval) || 5),
      };
      if (ghToken.trim()) patch.github_token = ghToken.trim();
      if (threadsToken.trim()) patch.threads_token = threadsToken.trim();
      if (ymToken.trim()) patch.yoomoney_token = ymToken.trim();

      await onSaveConfig(patch);
      setSavedToast(true);
      setTimeout(() => setSavedToast(false), 1800);
    } finally {
      setSaving(false);
    }
  };

  const handleOpenYooMoneyAuth = () => {
    const cid = ymClientId.trim();
    const redir = ymRedirectUri.trim();
    if (!cid || !redir.startsWith('https://')) {
      setYmWizardStatus({ ok: false, msg: t.settings.ymWizardNeedFields });
      return;
    }
    const authUrl =
      'https://yoomoney.ru/oauth/authorize?' +
      new URLSearchParams({
        client_id: cid,
        response_type: 'code',
        redirect_uri: redir,
        scope: 'account-info operation-history operation-details',
      }).toString();
    setYmWizardStatus({});
    void postWindowAction('open_url', { url: authUrl });
  };

  const handleExchangeYooMoneyCode = async () => {
    setYmWizardStatus({ busy: true });
    try {
      const res = await fetch('/api/yoomoney/oauth/exchange', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          client_id: ymClientId.trim(),
          client_secret: ymClientSecret.trim(),
          redirect_uri: ymRedirectUri.trim(),
          code_or_url: ymAuthCodeOrUrl.trim(),
        }),
      });
      const json = await res.json();
      setYmWizardStatus({ ok: Boolean(json.ok), msg: json.message || 'Done', busy: false });
      if (json.ok) {
        setYmAuthCodeOrUrl('');
        await onSaveConfig({});
      }
    } catch (e) {
      setYmWizardStatus({
        ok: false,
        msg: e instanceof Error ? e.message : 'Exchange failed',
        busy: false,
      });
    }
  };

  const handleCopyToken = async () => {
    if (!config?.extension_token) return;
    await navigator.clipboard.writeText(config.extension_token).catch(() => undefined);
    setCopiedToken(true);
    setTimeout(() => setCopiedToken(false), 1600);
  };

  const handleCheckUpdate = async () => {
    setUpdateInfo({ checking: true });
    try {
      const res = await fetch('/api/updater/check', { method: 'POST' });
      const json = await res.json();
      setUpdateInfo({
        checking: false,
        available: Boolean(json.available),
        latest: json.latest_version,
        message: json.message,
        download_url: json.download_url,
      });
    } catch {
      setUpdateInfo({ checking: false, message: 'GitHub check error' });
    }
  };

  const handleApplyUpdate = async () => {
    setUpdateInfo((s) => ({ ...s, checking: true }));
    const res = await fetch('/api/updater/apply', { method: 'POST' });
    const json = await res.json().catch(() => ({}));
    setUpdateInfo((s) => ({ ...s, checking: false, message: json.message }));
  };

  const navItems: { id: TabId; label: string; icon: React.ReactNode }[] = [
    { id: 'general', label: t.settings.tabs.general, icon: <Monitor className="w-4 h-4" /> },
    { id: 'github', label: t.settings.tabs.github, icon: <Github className="w-4 h-4" /> },
    { id: 'threads', label: t.settings.tabs.threads, icon: <MessageSquare className="w-4 h-4" /> },
    { id: 'yoomoney', label: t.settings.tabs.yoomoney, icon: <HeartHandshake className="w-4 h-4" /> },
    { id: 'votby', label: t.settings.tabs.votby, icon: <Lightbulb className="w-4 h-4" /> },
    { id: 'autoposter', label: t.settings.tabs.autoposter, icon: <CalendarClock className="w-4 h-4" /> },
    { id: 'updates', label: t.settings.tabs.updates, icon: <RefreshCw className="w-4 h-4" /> },
    { id: 'about', label: t.settings.tabs.about, icon: <Info className="w-4 h-4" /> },
  ];

  const inputCls =
    'w-full h-9 px-3 rounded-xl bg-white/[0.05] border border-white/12 text-xs text-white placeholder:text-[#96A6BD] focus:outline-none focus:border-[#5EEAD4]/60';

  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-50 bg-black/55 backdrop-blur-sm" />
        <Dialog.Content className="fixed left-1/2 top-1/2 z-50 w-[min(780px,94vw)] h-[min(560px,88vh)] -translate-x-1/2 -translate-y-1/2 rounded-2xl bg-[#0c121e]/95 backdrop-blur-2xl border border-white/15 shadow-2xl flex flex-col overflow-hidden">
          {/* Header */}
          <div className="h-12 px-4 border-b border-white/10 flex items-center justify-between shrink-0">
            <Dialog.Title className="text-sm font-semibold text-white">
              {t.settings.title}
            </Dialog.Title>
            <Dialog.Close asChild>
              <button
                type="button"
                className="h-7 w-7 rounded-lg hover:bg-white/10 text-[#B4C2D6] hover:text-white inline-flex items-center justify-center cursor-pointer"
                aria-label="Close"
              >
                <X className="w-4 h-4" />
              </button>
            </Dialog.Close>
          </div>

          {/* 2-pane Frosted Glass Body */}
          <div className="flex-1 min-h-0 flex">
            {/* Left Sidebar (~210px) */}
            <aside className="w-[210px] shrink-0 border-r border-white/10 p-3 flex flex-col gap-1">
              {navItems.map((item) => {
                const active = tab === item.id;
                return (
                  <button
                    key={item.id}
                    type="button"
                    onClick={() => setTab(item.id)}
                    className={`w-full px-3 py-2 rounded-xl text-xs font-medium flex items-center justify-between gap-2 cursor-pointer transition-colors ${active
                        ? 'bg-white/11 border border-white/15 text-white'
                        : 'text-[#B4C2D6] hover:bg-white/[0.06] hover:text-white border border-transparent'
                      }`}
                  >
                    <span className="inline-flex items-center gap-2 whitespace-nowrap">
                      {item.icon}
                      {item.label}
                    </span>
                    {active && <span className="w-1.5 h-1.5 rounded-full bg-[#22C55E]" />}
                  </button>
                );
              })}
            </aside>

            {/* Right Pane */}
            <div className="flex-1 min-w-0 p-5 ph-scroll flex flex-col gap-4">
              {tab === 'general' && (
                <>
                  <div className="py-2 flex items-center justify-between border-b border-white/8">
                    <span className="text-sm font-medium text-[#F4F7FB]">
                      {t.settings.langLabel}
                    </span>
                    <div className="ph-pill-track">
                      <button
                        type="button"
                        data-active={draftLang === 'ru'}
                        onClick={() => setDraftLang('ru')}
                        className="ph-pill-btn"
                      >
                        Русский
                      </button>
                      <button
                        type="button"
                        data-active={draftLang === 'en'}
                        onClick={() => setDraftLang('en')}
                        className="ph-pill-btn"
                      >
                        English
                      </button>
                    </div>
                  </div>

                  <ToggleRow
                    label={t.settings.autostartLabel}
                    desc={t.settings.autostartDesc}
                    checked={autostart}
                    onCheckedChange={setAutostart}
                  />

                  <div className="py-2.5 flex items-center justify-between gap-4 border-b border-white/8">
                    <span className="text-sm font-medium text-[#F4F7FB]">
                      {t.settings.monitorDefaultLabel}
                    </span>
                    <select
                      value={defaultMonitor}
                      onChange={(e) => setDefaultMonitor(Number(e.target.value))}
                      className="h-8 px-2.5 rounded-lg bg-[#141e30] border border-white/15 text-xs text-white"
                    >
                      {(monitors.length > 0 ? monitors : [{ id: 0, width: 1920, height: 1080, primary: true }]).map(
                        (m) => (
                          <option key={m.id} value={m.id}>
                            #{m.id + 1} ({m.width}×{m.height})
                          </option>
                        ),
                      )}
                    </select>
                  </div>

                  <div className="py-2.5 flex items-center justify-between gap-4 border-b border-white/8">
                    <span className="text-sm font-medium text-[#F4F7FB]">
                      {t.settings.defaultViewLabel}
                    </span>
                    <div className="ph-pill-track">
                      <button
                        type="button"
                        data-active={defaultView === 'analytics'}
                        onClick={() => setDefaultView('analytics')}
                        className="ph-pill-btn"
                      >
                        {t.views.analytics}
                      </button>
                      <button
                        type="button"
                        data-active={defaultView === 'hud'}
                        onClick={() => setDefaultView('hud')}
                        className="ph-pill-btn"
                      >
                        {t.views.hud}
                      </button>
                    </div>
                  </div>

                  <ToggleRow
                    label={t.settings.fullscreenStartLabel}
                    checked={fullscreenOnStart}
                    onCheckedChange={setFullscreenOnStart}
                  />
                  <ToggleRow
                    label={t.settings.pinTopLabel}
                    checked={alwaysOnTop}
                    onCheckedChange={setAlwaysOnTop}
                  />
                  <ToggleRow
                    label={t.settings.lanAccessLabel}
                    checked={lanAccess}
                    onCheckedChange={setLanAccess}
                  />
                  <ToggleRow
                    label={t.settings.demoModeLabel}
                    desc={t.settings.demoModeDesc}
                    checked={demoMode}
                    onCheckedChange={setDemoMode}
                  />
                </>
              )}

              {tab === 'github' && (
                <div className="flex flex-col gap-3.5">
                  <div>
                    <label className="block text-xs font-medium text-[#D6DFEC] mb-1.5">
                      {t.settings.ghUserLabel}
                    </label>
                    <input
                      value={ghUser}
                      onChange={(e) => setGhUser(e.target.value)}
                      placeholder="username"
                      className={inputCls}
                    />
                  </div>
                  <div>
                    <label className="block text-xs font-medium text-[#D6DFEC] mb-1.5">
                      {t.settings.ghFilterLabel}
                    </label>
                    <input
                      value={ghFilter}
                      onChange={(e) => setGhFilter(e.target.value)}
                      placeholder="pinshot, dlna-plus-mini-server"
                      className={inputCls}
                    />
                  </div>
                  <div>
                    <label className="block text-xs font-medium text-[#D6DFEC] mb-1.5">
                      {t.settings.ghTokenLabel}{' '}
                      {config?.has_github_token ? (
                        <span className="text-emerald-400 text-[11px] ml-1">(Saved)</span>
                      ) : null}
                    </label>
                    <input
                      type="password"
                      value={ghToken}
                      onChange={(e) => setGhToken(e.target.value)}
                      placeholder={config?.has_github_token ? '•••••••• (saved)' : 'ghp_...'}
                      className={inputCls}
                    />
                    <p className="text-[11px] text-[#96A6BD] mt-1 leading-relaxed">
                      {t.settings.ghTokenHint}
                    </p>
                  </div>
                  <div>
                    <label className="block text-xs font-medium text-[#D6DFEC] mb-1.5">
                      {t.settings.ghIntervalLabel}
                    </label>
                    <input
                      type="number"
                      min={1}
                      max={1440}
                      value={ghInterval}
                      onChange={(e) => setGhInterval(Number(e.target.value))}
                      className={`${inputCls} w-28`}
                    />
                  </div>
                </div>
              )}

              {tab === 'threads' && (
                <div className="flex flex-col gap-3.5">
                  <div>
                    <div className="text-xs font-medium text-[#D6DFEC] mb-1.5">
                      {t.settings.threadsModeLabel}
                    </div>
                    <div className="ph-pill-track">
                      {(['extension', 'api', 'both'] as const).map((m) => (
                        <button
                          key={m}
                          type="button"
                          data-active={threadsMode === m}
                          onClick={() => setThreadsMode(m)}
                          className="ph-pill-btn"
                        >
                          {m === 'extension'
                            ? 'Chrome Extension'
                            : m === 'api'
                              ? 'Threads API'
                              : lang === 'ru'
                                ? 'Оба'
                                : 'Both'}
                        </button>
                      ))}
                    </div>
                  </div>

                  <div className="rounded-xl border border-white/10 bg-white/[0.03] p-3.5 flex flex-col gap-2">
                    <div className="text-xs font-medium text-white">{t.settings.extTokenLabel}</div>
                    <div className="flex items-center gap-2">
                      <code className="flex-1 h-8 px-2.5 rounded-lg bg-black/30 border border-white/10 text-[11px] text-[#5EEAD4] flex items-center truncate ph-tabular">
                        {config?.extension_token || '...'}
                      </code>
                      <button
                        type="button"
                        onClick={() => void handleCopyToken()}
                        className="h-8 px-3 rounded-lg bg-white/10 hover:bg-white/15 text-xs text-white inline-flex items-center gap-1.5 whitespace-nowrap cursor-pointer"
                      >
                        {copiedToken ? <Check className="w-3.5 h-3.5 text-emerald-400" /> : <Copy className="w-3.5 h-3.5" />}
                        {copiedToken ? t.settings.copied : t.settings.copyToken}
                      </button>
                      <button
                        type="button"
                        onClick={() => void postWindowAction('open_extension_dir')}
                        className="h-8 px-3 rounded-lg bg-white/8 hover:bg-white/14 border border-white/10 text-xs text-[#D6DFEC] inline-flex items-center gap-1.5 whitespace-nowrap cursor-pointer"
                      >
                        <FolderOpen className="w-3.5 h-3.5 text-[#F6AD55]" />
                        {t.settings.openExtFolder}
                      </button>
                    </div>
                    <div className="mt-1 text-[11px] text-[#B4C2D6] leading-relaxed">
                      <span className="font-semibold text-[#F4F7FB]">{t.settings.extGuideTitle} </span>
                      {t.settings.extGuideSteps}
                    </div>
                  </div>

                  <div>
                    <label className="block text-xs font-medium text-[#D6DFEC] mb-1.5">
                      {t.settings.threadsUserIdLabel}
                    </label>
                    <input
                      value={threadsUserId}
                      onChange={(e) => setThreadsUserId(e.target.value)}
                      placeholder="1234567890"
                      className={inputCls}
                    />
                  </div>
                  <div>
                    <label className="block text-xs font-medium text-[#D6DFEC] mb-1.5">
                      {t.settings.threadsTokenLabel}{' '}
                      {config?.has_threads_token ? (
                        <span className="text-emerald-400 text-[11px] ml-1">(Saved)</span>
                      ) : null}
                    </label>
                    <input
                      type="password"
                      value={threadsToken}
                      onChange={(e) => setThreadsToken(e.target.value)}
                      placeholder={config?.has_threads_token ? '•••••••• (saved)' : 'THQ...'}
                      className={inputCls}
                    />
                  </div>
                  <div>
                    <label className="block text-xs font-medium text-[#D6DFEC] mb-1.5">
                      {t.settings.threadsIntervalLabel}
                    </label>
                    <input
                      type="number"
                      min={1}
                      max={1440}
                      value={threadsInterval}
                      onChange={(e) => setThreadsInterval(Number(e.target.value))}
                      className={`${inputCls} w-28`}
                    />
                  </div>
                </div>
              )}

              {tab === 'yoomoney' && (
                <div className="flex flex-col gap-3.5">
                  <div>
                    <div className="text-xs font-medium text-[#D6DFEC] mb-1.5">
                      {t.settings.ymModeLabel}
                    </div>
                    <div className="ph-pill-track">
                      {(['oauth', 'fundraise', 'both'] as const).map((m) => (
                        <button
                          key={m}
                          type="button"
                          data-active={ymMode === m}
                          onClick={() => setYmMode(m)}
                          className="ph-pill-btn"
                        >
                          {m === 'oauth'
                            ? 'OAuth API'
                            : m === 'fundraise'
                              ? lang === 'ru'
                                ? 'Страница сбора'
                                : 'Fundraise Page'
                              : lang === 'ru'
                                ? 'Оба'
                                : 'Both'}
                        </button>
                      ))}
                    </div>
                  </div>

                  <div>
                    <label className="block text-xs font-medium text-[#D6DFEC] mb-1.5">
                      {t.settings.ymTokenLabel}{' '}
                      {config?.has_yoomoney_token ? (
                        <span className="text-emerald-400 text-[11px] ml-1">(Saved)</span>
                      ) : null}
                    </label>
                    <input
                      type="password"
                      value={ymToken}
                      onChange={(e) => setYmToken(e.target.value)}
                      placeholder={config?.has_yoomoney_token ? '•••••••• (saved)' : '41001...'}
                      className={inputCls}
                    />
                  </div>

                  {/* Built-in OAuth Token Wizard */}
                  <div className="rounded-xl border border-[#34D399]/25 bg-[#34D399]/[0.05] p-3.5 flex flex-col gap-2.5">
                    <div className="flex items-center justify-between gap-2">
                      <span className="text-xs font-semibold text-white">{t.settings.ymWizardTitle}</span>
                      <button
                        type="button"
                        onClick={() =>
                          void postWindowAction('open_url', { url: 'https://yoomoney.ru/myservices/new' })
                        }
                        className="text-[11px] text-[#34D399] hover:underline inline-flex items-center gap-1 cursor-pointer"
                      >
                        myservices/new
                        <ExternalLink className="w-3 h-3" />
                      </button>
                    </div>
                    <p className="text-[11px] text-[#B4C2D6] leading-relaxed">{t.settings.ymWizardHint}</p>

                    <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
                      <input
                        value={ymClientId}
                        onChange={(e) => setYmClientId(e.target.value)}
                        placeholder={t.settings.ymClientIdLabel}
                        className={inputCls}
                      />
                      <input
                        type="password"
                        value={ymClientSecret}
                        onChange={(e) => setYmClientSecret(e.target.value)}
                        placeholder={t.settings.ymClientSecretLabel}
                        className={inputCls}
                      />
                    </div>

                    <div className="flex items-center gap-2">
                      <input
                        value={ymRedirectUri}
                        onChange={(e) => setYmRedirectUri(e.target.value)}
                        placeholder={`${t.settings.ymRedirectUriLabel} (https://...)`}
                        className={inputCls}
                      />
                      <button
                        type="button"
                        onClick={handleOpenYooMoneyAuth}
                        className="h-9 px-3.5 rounded-xl bg-[#34D399] hover:bg-[#28c088] text-[#051a12] font-semibold text-xs whitespace-nowrap cursor-pointer shrink-0 inline-flex items-center gap-1.5"
                      >
                        <ExternalLink className="w-3.5 h-3.5" />
                        {t.settings.ymOpenAuthBtn}
                      </button>
                    </div>

                    <div className="flex items-center gap-2">
                      <input
                        value={ymAuthCodeOrUrl}
                        onChange={(e) => setYmAuthCodeOrUrl(e.target.value)}
                        placeholder={t.settings.ymCodeInputLabel}
                        className={inputCls}
                      />
                      <button
                        type="button"
                        disabled={ymWizardStatus.busy || !ymAuthCodeOrUrl.trim()}
                        onClick={() => void handleExchangeYooMoneyCode()}
                        className="h-9 px-3.5 rounded-xl bg-white/12 hover:bg-white/20 disabled:opacity-50 text-white font-semibold text-xs whitespace-nowrap cursor-pointer shrink-0"
                      >
                        {t.settings.ymExchangeBtn}
                      </button>
                    </div>

                    {ymWizardStatus.msg && (
                      <div
                        className={`text-[11px] ${ymWizardStatus.ok ? 'text-emerald-300' : 'text-rose-300'
                          }`}
                      >
                        {ymWizardStatus.msg}
                      </div>
                    )}
                  </div>

                  <div>
                    <label className="block text-xs font-medium text-[#D6DFEC] mb-1.5">
                      {t.settings.ymLabelFilter}
                    </label>
                    <input
                      value={ymLabel}
                      onChange={(e) => setYmLabel(e.target.value)}
                      placeholder="optional label"
                      className={inputCls}
                    />
                  </div>

                  <div>
                    <label className="block text-xs font-medium text-[#D6DFEC] mb-1.5">
                      {t.settings.ymFundraiseUrlLabel}
                    </label>
                    <input
                      value={ymFundraiseUrl}
                      onChange={(e) => setYmFundraiseUrl(e.target.value)}
                      placeholder="https://yoomoney.ru/fundraise/..."
                      className={inputCls}
                    />
                  </div>

                  <div className="flex items-center justify-between gap-4">
                    <div>
                      <label className="block text-xs font-medium text-[#D6DFEC] mb-1">
                        {t.settings.ymIntervalLabel}
                      </label>
                      <input
                        type="number"
                        min={1}
                        max={1440}
                        value={ymInterval}
                        onChange={(e) => setYmInterval(Number(e.target.value))}
                        className={`${inputCls} w-28`}
                      />
                    </div>
                    <div className="flex-1">
                      <ToggleRow
                        label={t.settings.ymNotifyLabel}
                        checked={ymNotify}
                        onCheckedChange={setYmNotify}
                      />
                    </div>
                  </div>
                </div>
              )}

              {tab === 'votby' && (
                <div className="flex flex-col gap-4">
                  <div>
                    <label className="block text-xs font-medium text-[#D6DFEC] mb-1.5">
                      {t.settings.votbyProfileLabel}
                    </label>
                    <input
                      value={votbyProfile}
                      onChange={(e) => setVotbyProfile(e.target.value)}
                      placeholder="https://votby.ru/profile/5db06bb1-119d-43f1-975e-6e6978129ee2"
                      className={inputCls}
                    />
                    <p className="text-[11px] text-[#96A6BD] mt-1.5 leading-relaxed">
                      {t.settings.votbyProfileHint}
                    </p>
                  </div>

                  <div>
                    <label className="block text-xs font-medium text-[#D6DFEC] mb-1">
                      {t.settings.votbyIntervalLabel}
                    </label>
                    <input
                      type="number"
                      min={1}
                      max={1440}
                      value={votbyInterval}
                      onChange={(e) => setVotbyInterval(Number(e.target.value))}
                      className={`${inputCls} w-28`}
                    />
                  </div>
                </div>
              )}

              {tab === 'autoposter' && (
                <div className="flex flex-col gap-4">
                  <div>
                    <label className="block text-xs font-medium text-[#D6DFEC] mb-1.5">
                      {t.settings.autoposterRepoLabel}
                    </label>
                    <input
                      value={apRepo}
                      onChange={(e) => setApRepo(e.target.value)}
                      placeholder="88888x88888x88888-ops/threads-autoposter"
                      className={inputCls}
                    />
                    <p className="text-[11px] text-[#96A6BD] mt-1.5 leading-relaxed">
                      {t.settings.autoposterRepoHint}
                    </p>
                  </div>

                  <div>
                    <label className="block text-xs font-medium text-[#D6DFEC] mb-1.5">
                      {t.settings.autoposterDirLabel}
                    </label>
                    <input
                      value={apDir}
                      onChange={(e) => setApDir(e.target.value)}
                      placeholder="C:\_Projects\threads-autoposter"
                      className={inputCls}
                    />
                  </div>

                  <div>
                    <label className="block text-xs font-medium text-[#D6DFEC] mb-1">
                      {t.settings.autoposterIntervalLabel}
                    </label>
                    <input
                      type="number"
                      min={1}
                      max={1440}
                      value={apInterval}
                      onChange={(e) => setApInterval(Number(e.target.value))}
                      className={`${inputCls} w-28`}
                    />
                  </div>
                </div>
              )}

              {tab === 'updates' && (
                <div className="flex flex-col gap-4">
                  <div className="rounded-xl border border-white/10 bg-white/[0.03] p-4 flex items-center justify-between">
                    <div>
                      <div className="text-xs text-[#96A6BD]">{t.settings.currentVersion}</div>
                      <div className="ph-tabular text-xl font-bold text-white mt-0.5">v{appVersion || '1.1.0'}</div>
                    </div>
                    <button
                      type="button"
                      disabled={updateInfo.checking}
                      onClick={() => void handleCheckUpdate()}
                      className="h-9 px-4 rounded-xl bg-[#5EEAD4] hover:bg-[#4cd5bf] text-[#07151c] font-semibold text-xs inline-flex items-center gap-2 whitespace-nowrap cursor-pointer"
                    >
                      <RefreshCw className={`w-3.5 h-3.5 ${updateInfo.checking ? 'animate-spin' : ''}`} />
                      {t.settings.checkUpdates}
                    </button>
                  </div>

                  {updateInfo.message && (
                    <div className="rounded-xl border border-white/10 bg-white/[0.03] p-4 flex items-center justify-between gap-3 text-xs text-[#F4F7FB]">
                      <span>{updateInfo.message}</span>
                      {updateInfo.available && (
                        <button
                          type="button"
                          onClick={() => void handleApplyUpdate()}
                          className="h-8 px-3 rounded-lg bg-[#34D399] text-[#051a12] font-semibold inline-flex items-center gap-1.5 whitespace-nowrap cursor-pointer"
                        >
                          <Download className="w-3.5 h-3.5" />
                          {t.settings.installUpdate}
                        </button>
                      )}
                    </div>
                  )}
                </div>
              )}

              {tab === 'about' && (
                <div className="flex flex-col gap-4 text-xs text-[#D6DFEC] leading-relaxed">
                  <div className="rounded-xl border border-white/10 bg-white/[0.03] p-4">
                    <div className="text-base font-bold text-white">PulseHUD v{appVersion || '1.2.8'}</div>
                    <p className="mt-2">{t.settings.aboutDesc}</p>
                  </div>

                  <div className="rounded-xl border border-white/10 bg-white/[0.03] p-4">
                    <div className="font-semibold text-white mb-1">{t.settings.hotkeysTitle}</div>
                    <div className="ph-tabular text-[#B4C2D6]">{t.settings.hotkeysList}</div>
                  </div>

                  <div className="rounded-xl border border-white/10 bg-white/[0.03] p-4 flex flex-col gap-2">
                    <div className="font-semibold text-white">{t.settings.linksTitle}</div>
                    <button
                      type="button"
                      onClick={() =>
                        void postWindowAction('open_url', {
                          url: 'https://github.com/88888x88888x88888-ops/pulse-hud',
                        })
                      }
                      className="text-left text-[#5EEAD4] hover:underline inline-flex items-center gap-1.5 cursor-pointer"
                    >
                      <ExternalLink className="w-3.5 h-3.5" />
                      GitHub: 88888x88888x88888-ops/pulse-hud
                    </button>
                    <button
                      type="button"
                      onClick={() =>
                        void postWindowAction('open_url', {
                          url: 'https://88888x88888x88888-ops.github.io/apps-catalog/',
                        })
                      }
                      className="text-left text-[#38BDF8] hover:underline inline-flex items-center gap-1.5 cursor-pointer"
                    >
                      <ExternalLink className="w-3.5 h-3.5" />
                      {t.settings.catalogLink} (apps-catalog)
                    </button>
                    <button
                      type="button"
                      onClick={() =>
                        void postWindowAction('open_url', {
                          url: 'https://yoomoney.ru/fundraise/1LP6PQKIMJN.261125',
                        })
                      }
                      className="text-left text-[#34D399] hover:underline inline-flex items-center gap-1.5 cursor-pointer"
                    >
                      <HeartHandshake className="w-3.5 h-3.5" />
                      {t.settings.donateLink}
                    </button>
                  </div>
                </div>
              )}
            </div>
          </div>

          {/* Footer Save Bar */}
          {tab !== 'updates' && tab !== 'about' && (
            <div className="h-14 px-5 border-t border-white/10 flex items-center justify-end gap-3 shrink-0 bg-[#090f1b]/80">
              {savedToast && (
                <span className="text-xs text-[#34D399] inline-flex items-center gap-1">
                  <Check className="w-3.5 h-3.5" />
                  {t.settings.saved}
                </span>
              )}
              <button
                type="button"
                disabled={saving}
                onClick={() => void handleSave()}
                className="h-9 px-5 rounded-xl bg-[#F1F5F9] hover:bg-white text-[#0B101A] font-semibold text-xs whitespace-nowrap cursor-pointer transition-colors"
              >
                {saving ? t.settings.saving : t.settings.save}
              </button>
            </div>
          )}
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
