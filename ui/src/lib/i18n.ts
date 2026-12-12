import type { Lang, Period, ViewMode } from '../types';

export const COPY = {
  ru: {
    appName: 'PulseHUD',
    eyebrowPrefix: 'ТЕЛЕМЕТРИЯ РЕЛИЗОВ, THREADS И ВОТ БЫ!',
    allProjects: 'Все проекты',
    periods: {
      '7d': '7 дн',
      '30d': '30 дн',
      '90d': '90 дн',
      '1y': 'Год',
      all: 'Всё',
    } as Record<Period, string>,
    views: {
      analytics: 'Аналитика',
      hud: 'HUD экран',
    } as Record<ViewMode, string>,
    playTimeline: 'Динамика периода',
    pauseTimeline: 'Пауза',
    resetTimeline: 'Весь период',
    syncedAgo: 'Обновлено',
    syncing: 'Обновляю…',
    demoBadge: 'ДЕМО-ДАННЫЕ',
    demoBanner: 'Показан демонстрационный набор данных. Укажите ваш GitHub и источники в настройках.',
    openSettings: 'Настройки',
    exportPng: 'PNG-карточка',
    exportSaving: 'Сохраняю…',
    exportSaved: 'В Scr и буфер',
    editLayout: 'Настроить сетку',
    lockLayout: 'Зафиксировать',
    resetLayout: 'Сбросить сетку',
    layoutHint: 'Режим настройки: перетаскивайте модули за верхнюю панель и тяните за края или угол',
    modules: {
      trend: 'Динамика GitHub и Threads',
      donut: 'Проекты (доли)',
      votby: 'Вот бы! — Идеи',
      autoposter: 'Автопостер Threads',
      releases: 'Релизы и трафик GitHub',
      threads: 'Аналитика Threads',
    },
    monitorLabel: 'Монитор',
    primary: 'Основной',
    fullscreen: 'Полный экран (F11)',
    pinTop: 'Поверх всех окон',
    refreshNow: 'Обновить сейчас',
    about: 'О программе',
    kpi: {
      downloads: 'Скачивания релизов',
      githubViews: 'Просмотры GitHub',
      stars: 'Звёзды GitHub',
      threadsViews: 'Просмотры Threads',
      threadsEng: 'Вовлечённость Threads',
      vsPrev: 'к пред. периоду',
      medianLabel: 'медиана',
    },
    charts: {
      mainTitle: 'Динамика GitHub и Threads по дням',
      mainSub: 'Слева — скачивания/просмотры GitHub · справа — просмотры Threads · наведите для деталей',
      modeAll: 'Всё',
      modeGithub: 'GitHub',
      modeThreads: 'Threads',
      seriesDownloads: 'Скачивания (релизы)',
      seriesGhViews: 'Просмотры GitHub',
      seriesThreads: 'Просмотры Threads',
      seriesAvg7: '7д средняя',
      seriesBaseline: 'Медиана',
      tooltipReleases: 'Релизы в этот день',
      tooltipPosts: 'Публикаций',
      peakPrefix: 'пик',
      donutTitle: 'Проекты',
      donutSub: 'доля скачиваний',
      donutCenter: 'всего скачиваний',
    },
    sections: {
      releasesTitle: 'Релизы и файлы GitHub',
      releasesSub: 'Разбивка по архивам и переходы из Threads / веба',
      referrersTitle: 'Источники трафика GitHub (14 дн.)',
      noReferrers: 'Укажите GitHub Token в настройках, чтобы видеть просмотры и переходы с threads.com.',
      threadsTitle: 'Публикации Threads',
      threadsSub: 'Лучшие часы и выявление «залётов» по вашей медиане',
      bestHours: 'Лучшие часы постинга:',
      noBestHours: 'Накопите хотя бы 2–3 публикации, чтобы рассчитать лучшие часы.',
      viral: 'Залёт',
      below: 'Ниже медианы',
      normal: 'Норма',
      repackageBadge: 'В переупаковку',
      cooldownWarning: '3 поста ниже медианы — пауза на тему 14д',
      delta24hLabel: 'Δ 24ч',
      densityFollLabel: 'подп./1k',
      per1kLabel: 'реакц./1k',
      checkNow: 'Проверить',
      hudTickerTitle: 'Последние события',
      votbyTitle: 'Идеи «Вот бы!» (votby.ru)',
      votbySub: 'Охваты, реакции, закладки, комментарии и голоса по каждой опубликованной идее',
      votbyConfigure: 'Указать профиль votby.ru в настройках',
      votbyNoIdeas: 'Опубликованные идеи пока не найдены (идеи на модерации появятся здесь автоматически после публикации).',
      votbyPublishedLabel: 'Опубликовано',
      votbyFollowersLabel: 'Подписчики',
      votbyViewsLabel: 'Просмотры',
      votbyLikesLabel: 'Лайки',
      votbyBookmarksLabel: 'Закладки',
      votbyCommentsLabel: 'Комментарии',
      votbyVotesLabel: 'Голоса',
      votbyLastCommentPrefix: 'комм.',
      votbyPay: 'Готов платить',
      votbyUse: 'Готов использовать',
      votbyParticipate: 'Готов участвовать',
      votbyInvest: 'Готов инвестировать',
      votbyOpenProfile: 'Профиль',
      autoposterTitle: 'Автопостер Threads',
      autoposterSub: 'Очередь публикаций, черновики и статус GitHub Actions',
      autoposterConfigure: 'Укажите папку или GitHub-репозиторий автопостера в настройках',
      autoposterSendOn: 'Отправка ВКЛ',
      autoposterSendOff: 'Пауза',
      autoposterAutoRefresh: 'Auto-Refresh',
      autoposterQueue: 'Очередь',
      autoposterDrafts: 'Черновики',
      autoposterPublished: 'Вышло',
      autoposterActions: 'Actions',
      autoposterNoUpcoming: 'Очередь пуста — запланированных постов нет.',
      autoposterRecentTitle: 'Недавно вышли',
      autoposterStateScheduled: 'Одобрен',
      autoposterStateDue: 'К выходу',
      autoposterStateOverdue: 'Просрочен',
      autoposterStateDraft: 'Черновик',
      autoposterRunOk: 'Actions ОК',
      autoposterRunRunning: 'Выполняется…',
      autoposterRunErr: 'Ошибка Actions',
      autoposterCommentTag: '+коммент',
    },
    settings: {
      title: 'Настройки PulseHUD',
      tabs: {
        general: 'Общие и экран',
        github: 'GitHub',
        threads: 'Threads',
        votby: 'Вот бы!',
        autoposter: 'Автопостер',
        updates: 'Обновления',
        about: 'О программе',
      },
      save: 'Сохранить',
      saved: 'Сохранено',
      saving: 'Сохраняю…',
      langLabel: 'Язык интерфейса',
      autostartLabel: 'Загружать вместе с Windows',
      autostartDesc: 'Тихий запуск в системный трей при входе в систему',
      monitorDefaultLabel: 'Монитор при запуске',
      defaultViewLabel: 'Стартовый режим',
      fullscreenStartLabel: 'Сразу открывать на весь экран (HUD)',
      pinTopLabel: 'Поверх остальных окон',
      lanAccessLabel: 'Доступ по локальной сети (телефон / планшет)',
      demoModeLabel: 'Демо-режим',
      demoModeDesc: 'Подменяет живые данные учебным примером без реальных токенов',
      ghUserLabel: 'Ник или организация на GitHub',
      ghFilterLabel: 'Фильтр репозиториев (через запятую, пусто = все)',
      ghTokenLabel: 'GitHub Personal Access Token (необязательно)',
      ghTokenHint: 'Публичные релизы и скачивания работают без токена. Токен нужен только для Traffic API (просмотры и рефералы).',
      ghIntervalLabel: 'Интервал опроса GitHub (мин.)',
      threadsModeLabel: 'Источник данных Threads',
      extTokenLabel: 'Локальный токен для Chrome-расширения',
      extGuideTitle: 'Как подключить за 30 секунд (без Meta API):',
      extGuideSteps:
        '1. Откройте chrome://extensions → включите «Режим разработчика» → нажмите «Загрузить распакованное» и выберите папку extension/. 2. Нажмите на значок PulseHUD Sync в Chrome и вставьте токен выше. 3. Откройте свой профиль threads.com и нажмите «Синхронизировать».',
      copyToken: 'Копировать',
      copied: 'Скопировано',
      openExtFolder: 'Открыть папку extension/',
      threadsUserIdLabel: 'Threads User ID (опционально)',
      threadsTokenLabel: 'Threads Access Token (Meta Developers)',
      threadsIntervalLabel: 'Интервал Threads API (мин.)',
      votbyProfileLabel: 'Ссылка на профиль votby.ru или User UUID',
      votbyProfileHint: 'Вставьте https://votby.ru/profile/... или UUID. Токены и cookie не требуются — все опубликованные и будущие идеи подтягиваются автоматически через публичный API без накрутки просмотров.',
      votbyIntervalLabel: 'Интервал опроса «Вот бы!» (мин.)',
      autoposterRepoLabel: 'GitHub-репозиторий автопостера (owner/repo или URL)',
      autoposterRepoHint: 'Для приватного репозитория (например, 88888x88888x88888-ops/threads-autoposter) используется ваш GitHub Token или активная сессия gh CLI — это позволяет видеть актуальный статус Actions и опубликованные посты даже без git pull.',
      autoposterDirLabel: 'Локальная папка автопостера (резервный / локальный источник)',
      autoposterIntervalLabel: 'Интервал проверки автопостера (мин.)',
      currentVersion: 'Текущая версия',
      checkUpdates: 'Проверить обновления',
      installUpdate: 'Установить обновление',
      upToDate: 'У вас актуальная версия.',
      aboutDesc: 'Портативный мультимониторный дашборд для разработчиков: релизы и трафик GitHub (с историей глубже 14 дней), аналитика Threads и идеи «Вот бы!».',
      hotkeysTitle: 'Горячие клавиши',
      hotkeysList: 'F11 — полный экран · Ctrl+R — обновить · Ctrl+1..3 — перенести на монитор 1–3',
      linksTitle: 'Ссылки',
      catalogLink: 'Витрина всех программ',
    },
  },
  en: {
    appName: 'PulseHUD',
    eyebrowPrefix: 'RELEASES, THREADS & VOTBY TELEMETRY',
    allProjects: 'All projects',
    periods: {
      '7d': '7d',
      '30d': '30d',
      '90d': '90d',
      '1y': '1y',
      all: 'All',
    } as Record<Period, string>,
    views: {
      analytics: 'Analytics',
      hud: 'HUD View',
    } as Record<ViewMode, string>,
    playTimeline: 'Play timeline',
    pauseTimeline: 'Pause',
    resetTimeline: 'Full range',
    syncedAgo: 'Synced',
    syncing: 'Syncing…',
    demoBadge: 'DEMO DATA',
    demoBanner: 'Showing sample dataset. Configure your GitHub username and connectors in Settings.',
    openSettings: 'Settings',
    exportPng: 'PNG Card',
    exportSaving: 'Saving…',
    exportSaved: 'Saved & copied',
    editLayout: 'Customize grid',
    lockLayout: 'Lock grid',
    resetLayout: 'Reset grid',
    layoutHint: 'Edit mode: drag modules by their top bar and resize from any edge or corner',
    modules: {
      trend: 'GitHub & Threads Trend',
      donut: 'Projects Share',
      votby: 'Votby.ru — Ideas',
      autoposter: 'Threads Autoposter',
      releases: 'GitHub Releases & Traffic',
      threads: 'Threads Analytics',
    },
    monitorLabel: 'Display',
    primary: 'Primary',
    fullscreen: 'Fullscreen HUD (F11)',
    pinTop: 'Always on top',
    refreshNow: 'Refresh now',
    about: 'About',
    kpi: {
      downloads: 'Release Downloads',
      githubViews: 'GitHub Views',
      stars: 'GitHub Stars',
      threadsViews: 'Threads Views',
      threadsEng: 'Threads Eng. Rate',
      vsPrev: 'vs prev.',
      medianLabel: 'median',
    },
    charts: {
      mainTitle: 'Daily GitHub & Threads Activity',
      mainSub: 'Left axis: GitHub downloads/views · right axis: Threads views · hover for details',
      modeAll: 'All',
      modeGithub: 'GitHub',
      modeThreads: 'Threads',
      seriesDownloads: 'Downloads (releases)',
      seriesGhViews: 'GitHub Views',
      seriesThreads: 'Threads Views',
      seriesAvg7: '7d Avg',
      seriesBaseline: 'Baseline',
      tooltipReleases: 'Releases on this day',
      tooltipPosts: 'Posts',
      peakPrefix: 'peak',
      donutTitle: 'Projects',
      donutSub: 'download share',
      donutCenter: 'total downloads',
    },
    sections: {
      releasesTitle: 'GitHub Releases & Assets',
      releasesSub: 'Per-archive downloads and top referrers (threads.com / web)',
      referrersTitle: 'Top GitHub Referrers (14d)',
      noReferrers: 'Add an optional GitHub Token in Settings to unlock Traffic views and threads.com referrers.',
      threadsTitle: 'Threads Posts Performance',
      threadsSub: 'Best posting hours and breakout detection against your median',
      bestHours: 'Best posting hours:',
      noBestHours: 'Collect at least 2–3 posts to calculate best hours confidence.',
      viral: 'Breakout',
      below: 'Below median',
      normal: 'Normal',
      repackageBadge: 'Repackage',
      cooldownWarning: '3 posts below median — 14d topic cooldown',
      delta24hLabel: 'Δ 24h',
      densityFollLabel: 'foll./1k',
      per1kLabel: 'eng./1k',
      checkNow: 'Check',
      hudTickerTitle: 'Recent Activity',
      votbyTitle: 'Votby.ru Ideas Telemetry',
      votbySub: 'Views, likes, bookmarks, comments and poll votes across every published idea',
      votbyConfigure: 'Set votby.ru profile in Settings',
      votbyNoIdeas: 'No published ideas found yet (pending-moderation ideas appear automatically once published).',
      votbyPublishedLabel: 'Published',
      votbyFollowersLabel: 'Followers',
      votbyViewsLabel: 'Views',
      votbyLikesLabel: 'Likes',
      votbyBookmarksLabel: 'Bookmarks',
      votbyCommentsLabel: 'Comments',
      votbyVotesLabel: 'Votes',
      votbyLastCommentPrefix: 'comment',
      votbyPay: 'Ready to pay',
      votbyUse: 'Ready to use',
      votbyParticipate: 'Ready to join',
      votbyInvest: 'Ready to invest',
      votbyOpenProfile: 'Profile',
      autoposterTitle: 'Threads Autoposter',
      autoposterSub: 'Publishing queue, drafts & GitHub Actions status',
      autoposterConfigure: 'Set Autoposter folder or GitHub repository in Settings',
      autoposterSendOn: 'Send ON',
      autoposterSendOff: 'Paused',
      autoposterAutoRefresh: 'Auto-Refresh',
      autoposterQueue: 'Queued',
      autoposterDrafts: 'Drafts',
      autoposterPublished: 'Published',
      autoposterActions: 'Actions',
      autoposterNoUpcoming: 'Queue is empty — no scheduled posts.',
      autoposterRecentTitle: 'Recently published',
      autoposterStateScheduled: 'Approved',
      autoposterStateDue: 'Due now',
      autoposterStateOverdue: 'Overdue',
      autoposterStateDraft: 'Draft',
      autoposterRunOk: 'Actions OK',
      autoposterRunRunning: 'Running…',
      autoposterRunErr: 'Actions error',
      autoposterCommentTag: '+reply',
    },
    settings: {
      title: 'PulseHUD Settings',
      tabs: {
        general: 'General & Display',
        github: 'GitHub',
        threads: 'Threads',
        votby: 'Votby.ru',
        autoposter: 'Autoposter',
        updates: 'Updates',
        about: 'About',
      },
      save: 'Save',
      saved: 'Saved',
      saving: 'Saving…',
      langLabel: 'Interface language',
      autostartLabel: 'Start with Windows',
      autostartDesc: 'Launch silently to system tray on Windows sign-in',
      monitorDefaultLabel: 'Startup monitor',
      defaultViewLabel: 'Default layout',
      fullscreenStartLabel: 'Open fullscreen HUD on launch',
      pinTopLabel: 'Keep window always on top',
      lanAccessLabel: 'Allow LAN access (phone / tablet browser)',
      demoModeLabel: 'Demo Mode',
      demoModeDesc: 'Displays realistic sample metrics without live tokens',
      ghUserLabel: 'GitHub username or organization',
      ghFilterLabel: 'Repository filter (comma-separated, blank = all)',
      ghTokenLabel: 'GitHub Personal Access Token (optional)',
      ghTokenHint: 'Public releases & download counts require no token. PAT only unlocks Traffic views and referrers.',
      ghIntervalLabel: 'GitHub refresh interval (min)',
      threadsModeLabel: 'Threads collector mode',
      extTokenLabel: 'Local pairing token for Chrome Extension',
      extGuideTitle: 'Quick setup (30 seconds, no Meta API required):',
      extGuideSteps:
        '1. Open chrome://extensions → enable Developer mode → Load unpacked and select the extension/ folder. 2. Click PulseHUD Sync in Chrome and paste the token above. 3. Open your threads.com profile and click Sync.',
      copyToken: 'Copy',
      copied: 'Copied',
      openExtFolder: 'Open extension/ folder',
      threadsUserIdLabel: 'Threads User ID (optional)',
      threadsTokenLabel: 'Threads Access Token (Meta Developers)',
      threadsIntervalLabel: 'Threads API interval (min)',
      votbyProfileLabel: 'votby.ru profile URL or User UUID',
      votbyProfileHint: 'Paste https://votby.ru/profile/... or your UUID. No tokens or cookies needed — newly published ideas are tracked automatically via public API without incrementing views.',
      votbyIntervalLabel: 'Votby.ru refresh interval (min)',
      autoposterRepoLabel: 'Autoposter GitHub repository (owner/repo or URL)',
      autoposterRepoHint: 'Private repos (e.g. 88888x88888x88888-ops/threads-autoposter) reuse your GitHub Token or gh CLI session so HUD shows live Actions status and newly published posts even without git pull.',
      autoposterDirLabel: 'Local Autoposter folder (local / fallback source)',
      autoposterIntervalLabel: 'Autoposter refresh interval (min)',
      currentVersion: 'Current version',
      checkUpdates: 'Check for updates',
      installUpdate: 'Install update',
      upToDate: 'You are on the latest version.',
      aboutDesc: 'Portable multi-monitor dashboard for indie developers: GitHub releases & traffic (saved beyond 14 days), Threads analytics, and Votby.ru telemetry.',
      hotkeysTitle: 'Shortcuts',
      hotkeysList: 'F11 — Fullscreen · Ctrl+R — Refresh · Ctrl+1..3 — Move to Display 1–3',
      linksTitle: 'Links',
      catalogLink: 'All Utilities Catalog',
    },
  },
} as const;

export function formatNum(n: number, lang: Lang = 'ru'): string {
  return new Intl.NumberFormat(lang === 'ru' ? 'ru-RU' : 'en-US').format(Math.round(n));
}

export function formatDecimal(n: number, digits = 1, lang: Lang = 'ru'): string {
  return new Intl.NumberFormat(lang === 'ru' ? 'ru-RU' : 'en-US', {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  }).format(n);
}

export function formatBytes(bytes: number, lang: Lang = 'ru'): string {
  if (!bytes || bytes <= 0) return '0 B';
  const mb = bytes / (1024 * 1024);
  if (mb >= 1) return `${formatDecimal(mb, 2, lang)} ${lang === 'ru' ? 'МБ' : 'MB'}`;
  const kb = bytes / 1024;
  return `${formatDecimal(kb, 0, lang)} ${lang === 'ru' ? 'КБ' : 'KB'}`;
}

export function formatRelativeTime(iso: string | null | undefined, lang: Lang): string {
  if (!iso) return lang === 'ru' ? 'ожидание' : 'pending';
  const ts = Date.parse(iso);
  if (Number.isNaN(ts)) return iso;
  const diffSec = Math.max(0, Math.floor((Date.now() - ts) / 1000));
  if (diffSec < 60) return lang === 'ru' ? 'только что' : 'just now';
  const mins = Math.floor(diffSec / 60);
  if (mins < 60) return lang === 'ru' ? `${mins} мин. назад` : `${mins}m ago`;
  const hrs = Math.floor(mins / 60);
  if (hrs < 24) return lang === 'ru' ? `${hrs} ч. назад` : `${hrs}h ago`;
  const days = Math.floor(hrs / 24);
  return lang === 'ru' ? `${days} дн. назад` : `${days}d ago`;
}

export function formatPublishCountdown(
  publishAt: string | null | undefined,
  lang: Lang,
  now: Date = new Date(),
): string {
  if (!publishAt || !publishAt.trim()) {
    return lang === 'ru' ? 'без даты' : 'unscheduled';
  }
  const normalized = publishAt.trim().replace(' ', 'T');
  const ts = Date.parse(normalized);
  if (Number.isNaN(ts)) return publishAt;
  const diffMins = Math.round((ts - now.getTime()) / 60000);
  if (diffMins < -5) {
    const agoMins = Math.abs(diffMins);
    if (agoMins < 60) return lang === 'ru' ? `${agoMins} мин. назад` : `${agoMins}m ago`;
    const agoHrs = Math.floor(agoMins / 60);
    return lang === 'ru' ? `${agoHrs} ч. назад` : `${agoHrs}h ago`;
  }
  if (diffMins <= 1) return lang === 'ru' ? 'сейчас' : 'due now';
  if (diffMins < 60) return lang === 'ru' ? `через ${diffMins} мин` : `in ${diffMins}m`;
  const hrs = Math.floor(diffMins / 60);
  const remMins = diffMins % 60;
  if (hrs < 24) {
    return lang === 'ru'
      ? remMins > 0
        ? `через ${hrs} ч ${remMins} м`
        : `через ${hrs} ч`
      : remMins > 0
        ? `in ${hrs}h ${remMins}m`
        : `in ${hrs}h`;
  }
  const days = Math.floor(hrs / 24);
  const remHrs = hrs % 24;
  return lang === 'ru'
    ? remHrs > 0
      ? `через ${days} д ${remHrs} ч`
      : `через ${days} д`
    : remHrs > 0
      ? `in ${days}d ${remHrs}h`
      : `in ${days}d`;
}
