export type ProductState = "prelaunch" | "public" | "live";
export type ProductKind = string;
export type Channel = "stable" | "beta" | "nightly";
export type Os = "macos" | "windows" | "linux" | "android" | "other";
export type Arch = "arm64" | "x86_64";
export type Route = string;
export type Source = "none" | "fixture" | "live";
export type Availability = "unreleased" | "no-release" | "available" | "other-platform";

export interface Artifact {
  platform: string;
  arch: string;
  kind: string;
  file: string;
  url: string;
  bytes: number;
  sha256: string;
  minimum_os: string;
  signature?: string;
}

export interface Release {
  version: string;
  published: string;
  notes: string;
  commit?: string;
  artifacts: Artifact[];
  history?: Release[];
}

export interface Product {
  id: string;
  name: string;
  kind: ProductKind;
  summary: string;
  identifier: string;
  repository: string;
  licence: string;
  project_extensions?: string[];
  state: ProductState;
  agents?: { mcp: boolean; mcp_launch?: { binary?: string; command?: string; args: string[] }; skills: boolean };
  channels: Partial<Record<Channel, Release>>;
  held_back?: HeldBack;
}

export interface HeldBack {
  version: string;
  signature: "missing" | "untrusted";
  why: string;
}

export interface Catalog {
  format: "formai-catalog";
  format_version: 1;
  generated: string;
  origin: string;
  fixture?: boolean;
  products: Product[];
}

export interface ExtensionSignature {
  publisher: string;
  algorithm: "ed25519";
  value: string;
}

export interface ExtensionEntry {
  id: string;
  name: string;
  product: string;
  kind: string;
  author: string;
  description: string;
  version: string;
  url: string;
  sha256: string;
  bytes?: number;
  licence: string;
  minimum_app?: string;
  native: boolean;
  permissions: string[];
  signature?: ExtensionSignature;
  support?: string;
  homepage?: string;
  api?: string;
  verified?: boolean;
  source?: string;
  registry_commit?: string;
  blocked?: string;
}

export interface ExtensionBlocked {
  id: string;
  versions: string[];
  reason: string;
  date?: string;
}

export interface ExtensionTurnedOff {
  id: string;
  name: string;
  product: string;
  version: string;
  reason: string;
}

export interface ExtensionContributes {
  panels: { id: string; title: string; location: string }[];
  commands: { id: string; title: string; panel?: string }[];
}

export interface SelfUpdate {
  configured: boolean;
  current: string;
  available: string | null;
  notes: string | null;
  action: "none" | "install" | "download";
  page: string;
  asks_password: boolean;
}

export interface SelfStage {
  version: string;
  step: "download" | "install";
  have: number;
  total: number;
}

export interface MediaItem {
  id: string;
  title: string;
  kind: "image" | "video" | "audio" | "template";
  product: string | null;
  creator: string;
  licence: string;
  source_url: string;
  file: string;
  bytes: number;
  thumbnail: string | null;
  tags: string[];
}

export interface SavedMedia {
  id: string;
  title: string;
  kind: string;
  creator: string;
  licence: string;
  source_url: string;
  file: string;
  credit: string;
}

export interface MediaView {
  index: { items: MediaItem[] } | null;
  credits: string[];
  index_error: string | null;
  store?: string | null;
  store_note?: string | null;
  saved: SavedMedia[];
  library: string;
}

export interface FontStyleEntry {
  style: string;
  weight: number;
  italic: boolean;
  file: string;
  url: string;
  bytes: number;
  sha256: string;
}

export interface FontFamilyEntry {
  id: string;
  family: string;
  foundry: string;
  licence: string;
  category: string;
  styles: FontStyleEntry[];
}

export interface InstalledFont {
  family: string;
  style: string;
  family_id: string | null;
  file: string;
  sha256: string;
  source: "index" | "own" | "fontsource" | "google";
  licence: string | null;
}

export type WebFontSource = "fontsource" | "google";

export interface WebFontFamily {
  id: string;
  family: string;
  category: string;
  subsets: string[];
  weights: number[];
  italic: boolean;
  variable: boolean;
}

export interface WebFontCatalogue {
  source: WebFontSource;
  on: boolean;
  families: WebFontFamily[];
}

export interface WebFontDetail {
  source: WebFontSource;
  id: string;
  family: string;
  category: string;
  licence: string | null;
  licence_url: string | null;
  credit: string | null;
  subset: string | null;
  faces: { weight: number; italic: boolean; style: string }[];
  installable: boolean;
}

export interface FontsView {
  index: { families: FontFamilyEntry[] } | null;
  index_error: string | null;
  store?: string | null;
  store_note?: string | null;
  installed: InstalledFont[];
  updates?: InstalledFont[];
  folder: string;
}

export interface ProjectFile {
  path: string;
  name: string;
  folder: string;
  product: string;
  bytes: number;
  modified: number;
  versions: number;
  preview?: string | null;
}

export interface FolderView {
  path: string;
  keep_versions: boolean;
  exists: boolean;
  files: number;
  bytes: number;
}

export interface FilesScan {
  scan: { folders: FolderView[]; files: ProjectFile[]; truncated: boolean; new_versions: number };
  suggested: string;
}

export interface FileVersion {
  id: string;
  at: number;
  size: number;
  sha256: string;
  reason: string;
}

export interface TextFacts {
  lines: number;
  words: number;
  whole: boolean;
  first_lines: string;
}

export interface FileHash {
  sha256: string | null;
  bytes: number;
  limit: number;
}

export interface Downloaded {
  path: string;
  zipped: boolean;
}

export interface StorageView {
  formportal: { what: string; path: string; bytes: number }[];
  formportal_bytes: number;
  folders: FolderView[];
}

export interface AgentClient {
  client: "claude" | "codex" | "cursor" | "antigravity" | "grok";
  label: string;
  state: "connected" | "not-connected" | "taken" | "no-client";
  note: string | null;
}

export interface McpCheck {
  ok: boolean;
  name: string | null;
  version: string | null;
  tools: number | null;
  says: string;
  fix?: string;
  last_lines?: string[];
}

export interface AgentsView {
  surface: boolean;
  declared?: boolean;
  server_name: string;
  clients: AgentClient[];
}

export interface DesktopEntry {
  outcome: "none" | "added" | "updated" | "kept" | "off" | "failed";
  appimage: boolean;
  enabled: boolean;
  path: string;
}

export interface OwnAgent {
  client: string;
  label: string;
  state: AgentClient["state"];
  program: string | null;
  config: string | null;
  command: string | null;
  current: boolean;
  note: string | null;
  fixed: string | null;
}

export interface GithubAccount {
  login: string;
  name: string | null;
  scopes: string[];
}

export interface GithubStatus {
  configured: boolean;
  account: GithubAccount | null;
}

export interface KeyState {
  provider: string;
  present: boolean;
  last4?: string | null;
  kept?: "system" | "file" | "page" | null;
}

export type StockKind = "image" | "video" | "audio";

export interface StockSource {
  id: string;
  name: string;
  kinds: StockKind[];
  needs_key: boolean;
  key_page: string | null;
  home: string;
  on: boolean;
}

export interface StockItem {
  id: string;
  source: string;
  source_name: string;
  kind: StockKind;
  title: string;
  author: string;
  author_url: string | null;
  page_url: string;
  licence: string;
  licence_url: string | null;
  nc: boolean;
  nd: boolean;
  width: number | null;
  height: number | null;
  seconds: number | null;
  thumb: boolean;
  credit: string;
  file_note: string;
}

export interface StockPage {
  source: string;
  kind: StockKind;
  query: string;
  page: number;
  more: boolean;
  items: StockItem[];
}

export interface DeviceCode {
  device_code: string;
  user_code: string;
  verification_uri: string;
  expires_in: number;
  interval: number;
}

export type GithubPoll = { state: "waiting"; interval: number } | { state: "signed-in"; account: GithubAccount };

export interface GithubFork {
  repo: string;
  url: string;
  existed: boolean;
}

export interface SharedFolder {
  folder: string;
  repo: string;
  url: string;
  invited: string[];
}

export interface JoinedLibrary {
  repo: string;
  folder: string;
}

export interface PublishedFile {
  file: string;
  repo: string;
  path: string;
  sha: string;
  url: string;
}

export interface SharesView {
  shared: SharedFolder[];
  joined: JoinedLibrary[];
  published: PublishedFile[];
  invitations: { id: number; repo: string; from: string }[];
  portfolio?: string | null;
}

export interface SyncReport {
  repo: string;
  url: string;
  folder: string;
  sent: number;
  received: number;
  unchanged: number;
  skipped: string[];
  invited: string[];
}

export interface PolicyView {
  managed_by: string | null;
  system: boolean;
  path: string;
  locked: string[];
  catalog: string | null;
  apps: string[] | null;
  channels: Channel[] | null;
  extensions: boolean;
  sideload: boolean;
}

export interface InstalledExtension {
  id: string;
  name: string;
  product: string;
  kind: string;
  version: string;
  sha256: string;
  source: "catalogue" | "sideload";
  signed_by: string | null;
  native: boolean;
  permissions: string[];
  enabled: boolean;
  description?: string;
  api?: string;
  contributes?: ExtensionContributes;
  blocked?: string;
}

export interface ExtensionsView {
  index: ExtensionIndex | null;
  index_error: string | null;
  store?: string | null;
  store_note?: string | null;
  installed: InstalledExtension[];
}

export interface ExtensionIndex {
  format: "formai-extensions";
  format_version: 1;
  name: string;
  description?: string;
  fixture?: boolean;
  publishers: { id: string; name: string; public_key: string; url?: string }[];
  packages: ExtensionEntry[];
  blocked?: ExtensionBlocked[];
  turned_off?: ExtensionTurnedOff[];
}

export interface Platform {
  os: Os;
  arch: Arch;
}

export type AgentChoice = "ask" | "allowed" | "blocked";

export interface AgentAccess {
  outside_agents: AgentChoice;
  stored: AgentChoice;
  seal: "sealed" | "broken" | "unavailable" | "none";
  seal_broken: boolean;
}

export interface Preferences {
  auto_update: boolean;
  auto_update_beta: boolean;
  only_when_closed: boolean;
  notices: boolean;
  per_app: Record<string, boolean>;
  keep_previous: boolean;
  quiet: NoticeCategory[];
  language: string | null;
  open_at_login: boolean;
  supporter_code?: string | null;
  ask_site?: boolean;
  linux_package?: LinuxPackage;
  apps_folder?: string | null;
  location_asked?: boolean;
  graphics?: GraphicsMode;
}

export type PlaceName = "apps" | "files" | "extensions" | "stock" | "fonts";

export interface PlaceView {
  place: PlaceName;
  path: string;
  default: string;
  custom: boolean;
}

export interface AppFolderView {
  product: string;
  path: string;
  folder: string;
  default: string;
  custom: boolean;
}

export type GraphicsMode = "auto" | "standard" | "compatibility" | "software";

export interface GraphicsView {
  chosen: GraphicsMode;
  used: GraphicsMode;
  detected: { mode: GraphicsMode; adapters: string[]; reason: string };
  env: [string, string][];
}

export interface AppsFolder {
  path: string;
  default: string;
  custom: boolean;
}

export type LinuxPackage = "auto" | "appimage" | "deb" | "rpm" | "flatpak";
export const LINUX_ORDER: string[] = ["appimage", "deb", "rpm", "flatpak"];

export type NoticeCategory = "updates" | "installs" | "library" | "agents" | "learn" | "system";

export interface TutorialStep {
  title: string;
  body: string;
  route: string | null;
  url: string | null;
}

export interface Tutorial {
  id: string;
  product: string;
  title: string;
  summary: string;
  minutes: number;
  level: string;
  steps: TutorialStep[];
  done_steps: number[];
  finished: boolean;
}

export interface LearnView {
  index_error: string | null;
  tutorials: Tutorial[];
}

export interface RepairFinding {
  kind: "missing" | "broken" | "previous" | "leftover" | "staging" | "download";
  product: string | null;
  channel: Channel | null;
  path: string;
  bytes: number;
  problem: string;
  fix: string;
  fixed: boolean;
  error: string | null;
}

export interface RepairReport {
  checked: number;
  findings: RepairFinding[];
  fixed: number;
  freed: number;
}

export interface WebPlan {
  url: string;
  host: string;
  name: string;
  product: string;
  folder: string;
}

export interface AssistantAgent {
  client: string;
  label: string;
  path: string | null;
  hint?: string | null;
}

export interface ModelProvider {
  id: string;
  kind: "preset" | "custom";
  name: string;
  base_url: string;
  model: string;
  key_ref: string;
}

export interface ModelKey {
  id: string;
  present: boolean;
  last4: string | null;
  kept: string | null;
}

export interface ModelProvidersView {
  providers: { active: string; list: ModelProvider[] };
  assistant: { enabled: boolean };
  keys: ModelKey[];
}

export interface ModelEntry {
  id: string;
  messages: boolean;
}

export interface UpdateOutcome {
  product: string;
  channel: Channel;
  from: string;
  to: string;
  error: string | null;
}

export interface InstallRecord {
  product: string;
  channel: Channel;
  version: string;
  previous: string | null;
  path?: string | null;
  sha256?: string | null;
  installed_at?: number | null;
}

export interface ChannelView {
  product: string;
  channel: Channel;
  availability: Availability;
  version: string | null;
  artifact: Artifact | null;
}

export interface UpcomingDay {
  at: string;
  count: number;
  sealed?: boolean;
}

export interface UpcomingView {
  known: boolean;
  dated: UpcomingDay[];
  undated: number;
  supporters: number;
  checked: number;
  stale: boolean;
  launched?: number | null;
}

export interface BenchAxis {
  pct: number | null;
  full: number;
  partial: number;
  none: number;
  untested: number;
  total: number;
  starred: number;
  rank: number | null;
  of: number;
}

export interface BenchGrade {
  version: string;
  date: string;
  release: string;
  methodology: string;
  comparable: boolean;
  parity: BenchAxis | null;
  beyond: BenchAxis | null;
}

export interface BenchPlace {
  pct: number | null;
  rank: number | null;
}

export interface BenchRival {
  id: string;
  name: string;
  version?: string | null;
  parity: BenchPlace | null;
  beyond: BenchPlace | null;
}

export interface BenchApp {
  id: string;
  name: string;
  against: string | null;
  page: string;
  current: BenchGrade;
  history: BenchGrade[];
  rivals: BenchRival[];
}

export interface BenchmarksView {
  scores: { format: string; format_version: number; release: string; methodology: string; built: string; apps: BenchApp[] };
  source: "bundled" | "site";
  state: "kept" | "current" | "unreachable" | "unreadable" | "off";
  checked: number;
}

export interface SupporterTile {
  name: string;
  at: string | null;
}

export interface SupporterView {
  state: "none" | "supporter" | "no" | "unreachable" | "unchecked";
  supporter: boolean;
  until: string | null;
  upcoming: SupporterTile[];
  checked: number;
  stale: boolean;
}

export interface TemplateItem {
  id: string;
  kind: "template" | "demo";
  name: string;
  description: string;
  path: string;
  bytes: number;
  sha256: string;
  licence: string;
  credit: string;
  preview?: string | null;
}

export interface TemplateApp {
  id: string;
  name: string;
  licence: string;
  version: string;
  items: TemplateItem[];
}

export interface TemplateIndex {
  format: string;
  format_version: number;
  generated: string;
  apps: TemplateApp[];
}

export interface TemplatesView {
  index: TemplateIndex;
  fetched: number;
  folder: string;
  downloaded: Record<string, string>;
}

export interface TemplateDownload {
  id: string;
  app: string;
  path: string;
  unpacked: boolean;
}

export type JobStep = "signature" | "pick" | "address" | "download" | "sha256" | "unpack" | "place" | "find" | "swap" | "hold";

export interface StepReport {
  step: JobStep;
  detail: string;
}

export interface JobEvent {
  key: string;
  product: string;
  channel: Channel;
  phase: "start" | "step" | "end";
  kind?: "install" | "rollback";
  version?: string;
  newest?: boolean;
  step?: JobStep;
  detail?: string;
  error?: string | null;
}
