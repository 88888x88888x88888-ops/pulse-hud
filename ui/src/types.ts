export type Lang = 'ru' | 'en';
export type Period = '7d' | '30d' | '90d' | '1y' | 'all';
export type ViewMode = 'analytics' | 'hud';

export interface MonitorInfo {
  id: number;
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
  primary: boolean;
}

export interface RepoAsset {
  name: string;
  size_bytes: number;
  downloads: number;
  updated_at: string;
}

export interface RepoRelease {
  tag: string;
  name: string;
  published_at: string;
  total_downloads: number;
  assets: RepoAsset[];
}

export interface RepoReferrer {
  referrer: string;
  count: number;
  uniques: number;
}

export interface RepoSummary {
  name: string;
  full_name: string;
  stars: number;
  forks: number;
  open_issues: number;
  total_downloads: number;
  views_total: number;
  views_uniques: number;
  clones_total: number;
  latest_tag: string;
  latest_published_at: string;
  releases: RepoRelease[];
  referrers: RepoReferrer[];
}

export interface ThreadsPostItem {
  id: string;
  permalink: string;
  text: string;
  published_at: string;
  views: number;
  likes: number;
  replies: number;
  reposts: number;
  quotes: number;
  shares: number;
  eng_rate: number;
  status: 'viral' | 'normal' | 'below';
}

export interface BestHourSlot {
  hour: number;
  label: string;
  median_views: number;
  post_count: number;
  confidence: 'high' | 'medium' | 'low';
}

export interface DonationRecord {
  operation_id: string;
  amount: number;
  currency: string;
  datetime: string;
  title: string;
  message: string;
  label: string;
  is_new?: boolean;
}

export interface VotbyIdeaRecord {
  id: string;
  url: string;
  title: string;
  category: string;
  platform: string;
  stage: string;
  created_at: string;
  updated_at: string;
  last_comment_at?: string;
  views: number;
  likes: number;
  bookmarks: number;
  comments: number;
  votes_total: number;
  ready_to_pay: number;
  ready_to_use: number;
  ready_to_participate: number;
  ready_to_invest: number;
}

export interface VotbySummary {
  user_id: string;
  user_name: string;
  followers_count: number;
  total_user_ideas: number;
  published_count: number;
  total_views: number;
  total_likes: number;
  total_bookmarks: number;
  total_comments: number;
  total_votes: number;
  ready_to_pay: number;
  ready_to_use: number;
  ready_to_participate: number;
  ready_to_invest: number;
}

export interface FundraiseProgress {
  url: string;
  collected: number | null;
  goal: number | null;
  currency: string;
  supporters: number | null;
  status: 'ok' | 'counter_hidden' | 'not_configured' | 'error';
  checked_at: string;
  error?: string;
}

export interface DailyPoint {
  date: string;
  github_downloads: number;
  github_views: number;
  github_uniques: number;
  threads_views: number;
  threads_posts: number;
  yoomoney_amount: number;
  yoomoney_count: number;
  release_events: string[];
  thread_events: string[];
  repo_downloads?: Record<string, number>;
}

export interface SourceStatus {
  state: 'ok' | 'syncing' | 'unconfigured' | 'error' | 'demo';
  last_sync_at: string | null;
  message: string;
}

export interface AutoposterWorkflowRun {
  id: number;
  status: string;
  conclusion: string;
  event: string;
  created_at: string;
  updated_at: string;
  html_url: string;
}

export interface AutoposterPostItem {
  id: string;
  filename: string;
  publish_at: string;
  approved: boolean;
  language: string;
  networks: string[];
  preview: string;
  media_count: number;
  has_comment: boolean;
  state: 'scheduled' | 'due' | 'overdue' | 'draft' | 'published' | string;
  published_url: string | null;
}

export interface AutoposterSummary {
  source_mode: string;
  post_send: boolean;
  actions_auto_refresh: boolean;
  content_languages: string[];
  repo: string;
  local_dir: string;
  queued_count: number;
  draft_count: number;
  overdue_count: number;
  published_count: number;
  last_run: AutoposterWorkflowRun | null;
  upcoming: AutoposterPostItem[];
  recent_published: AutoposterPostItem[];
}

export interface KpiMetric {
  value: number;
  delta_pct: number | null;
  secondary: string;
  sparkline: number[];
}

export interface DashboardResponse {
  revision: number;
  demo_mode: boolean;
  app_version?: string;
  period: Period;
  selected_repo: string;
  generated_at: string;
  repos_list: string[];
  kpis: {
    downloads: KpiMetric;
    github_views: KpiMetric;
    stars: KpiMetric;
    threads_views: KpiMetric;
    threads_eng: KpiMetric;
    yoomoney: KpiMetric;
  };
  series: DailyPoint[];
  median_downloads_or_views: number;
  threads_median_views: number;
  repos: RepoSummary[];
  top_referrers: RepoReferrer[];
  threads_profile: {
    handle: string;
    followers: number;
    total_posts: number;
    connection_mode: string;
  };
  threads_posts: ThreadsPostItem[];
  best_hours: BestHourSlot[];
  donations: DonationRecord[];
  fundraise: FundraiseProgress;
  votby_ideas: VotbyIdeaRecord[];
  votby_summary: VotbySummary;
  autoposter?: AutoposterSummary;
  sources: {
    github: SourceStatus;
    threads: SourceStatus;
    yoomoney: SourceStatus;
    votby?: SourceStatus;
    autoposter?: SourceStatus;
  };
  available_update?: {
    current_version: string;
    latest_version: string;
    available: boolean;
    download_url: string | null;
    message: string;
  } | null;
}

export interface AppConfigDto {
  lang: Lang;
  autostart: boolean;
  default_monitor: number;
  default_view: ViewMode;
  default_period?: Period;
  default_repo?: string;
  fullscreen_on_start: boolean;
  always_on_top: boolean;
  lan_access: boolean;
  port: number;
  demo_mode: boolean;
  github_username: string;
  github_repos_filter: string;
  has_github_token: boolean;
  github_interval_mins: number;
  threads_mode: 'extension' | 'api' | 'both';
  threads_user_id: string;
  has_threads_token: boolean;
  extension_token: string;
  threads_interval_mins: number;
  yoomoney_mode: 'oauth' | 'fundraise' | 'both';
  has_yoomoney_token: boolean;
  yoomoney_label: string;
  yoomoney_fundraise_url: string;
  yoomoney_interval_mins: number;
  yoomoney_notify_tray: boolean;
  votby_profile: string;
  votby_interval_mins: number;
  autoposter_dir?: string;
  autoposter_repo?: string;
  autoposter_interval_mins?: number;
  layouts_json?: string;
}
