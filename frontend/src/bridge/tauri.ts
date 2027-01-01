import type { AgentAccess, RepairReport, WebPlan, AssistantAgent, LearnView, AgentClient, AgentsView, FontsView, MediaView, FilesScan, FileVersion, StorageView, Catalog, Channel, ExtensionsView, InstalledExtension, InstallRecord, Platform, PolicyView, Preferences, SelfUpdate, UpdateOutcome, GithubStatus, DeviceCode, GithubPoll, GithubFork, SharesView, SyncReport, PublishedFile, UpcomingView, SupporterView } from "../engine/types.ts";
import type { KeyState } from "../engine/types.ts";
import type { SavedMedia, StockPage, StockSource } from "../engine/types.ts";
import type { SelfStage, StepReport } from "../engine/types.ts";
import type { AppsFolder, AppFolderView, GraphicsView, PlaceView } from "../engine/types.ts";
import type { Downloaded, FileHash, TextFacts } from "../engine/types.ts";
import type { Bridge } from "./index.ts";

interface TauriGlobal {
  core: { invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> };
  event: { listen<T>(name: string, handler: (event: { payload: T }) => void): Promise<() => void> };
}

interface RawInstall {
  product: string;
  channel: Channel;
  current: { version: string; path?: string; sha256?: string; installed_at?: number };
  previous?: { version: string } | null;
}

interface RawProgress {
  product: string;
  channel: Channel;
  have: number;
  total: number;
}

export const CATALOG_KEY = "formportal-catalog-url";
export const UNSIGNED_KEY = "formportal-allow-unsigned";
export const DEFAULT_CATALOG = "https://dl.formai.tools/catalog/apps.json";

const tauri = (): TauriGlobal => {
  const host = window as unknown as { __TAURI__?: TauriGlobal; __FORMPORTAL_ANDROID__?: TauriGlobal };
  return (host.__TAURI__ ?? host.__FORMPORTAL_ANDROID__) as TauriGlobal;
};

function stored(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

export const catalogUrl = (): string => stored(CATALOG_KEY) || DEFAULT_CATALOG;
export const allowUnsigned = (): boolean => stored(UNSIGNED_KEY) === "yes";

const record = (raw: RawInstall): InstallRecord => ({
  product: raw.product,
  channel: raw.channel,
  version: raw.current.version,
  previous: raw.previous?.version ?? null,
  path: raw.current.path ?? null,
  sha256: raw.current.sha256 ?? null,
  installed_at: raw.current.installed_at ?? null,
});

interface RawStep {
  product: string;
  channel: Channel;
  step: StepReport["step"];
  detail: string;
}

const steps = async (product: string, channel: Channel, step?: (report: StepReport) => void): Promise<() => void> =>
  step
    ? tauri().event.listen<RawStep>("install-step", ({ payload }) => {
        if (payload.product === product && payload.channel === channel) step({ step: payload.step, detail: payload.detail });
      })
    : () => {};

export const tauriBridge: Bridge = {
  source: "live",
  platform: () => tauri().core.invoke<Platform>("platform"),
  notices: () => tauri().core.invoke<string>("notices"),
  catalog: () => tauri().core.invoke<Catalog>("catalog", { url: catalogUrl(), allowUnsigned: allowUnsigned() }),
  catalogKept: () => tauri().core.invoke<Catalog>("catalog_kept", { url: catalogUrl(), allowUnsigned: allowUnsigned() }).catch(() => null),
  extensions: () => tauri().core.invoke<ExtensionsView>("extensions", { allowUnsigned: allowUnsigned() }),
  installExtension: ({ id, path }) =>
    tauri().core.invoke<InstalledExtension>("extension_install", { id: id ?? null, path: path ?? null, allowUnsigned: allowUnsigned() }),
  removeExtension: async (product, id) => {
    await tauri().core.invoke<null>("extension_remove", { product, id });
  },
  enableExtension: async (product, id, enabled) => {
    await tauri().core.invoke<InstalledExtension>("extension_enable", { product, id, enabled });
  },
  selfUpdateCheck: () => tauri().core.invoke<SelfUpdate>("self_update_check", { url: catalogUrl(), allowUnsigned: allowUnsigned() }),
  selfUpdateInstall: async (stage) => {
    const stop = await tauri().event.listen<SelfStage>("self-update", ({ payload }) => stage(payload));
    try {
      await tauri().core.invoke<null>("self_update_install");
    } finally {
      stop();
    }
  },
  onVersionsKept: (handler) => {
    void tauri().event.listen<string[]>("versions-kept", ({ payload }) => handler(payload));
  },
  onFileDrop: (handler) => {
    const events = tauri().event;
    void events.listen<{ paths?: string[] }>("tauri://drag-enter", ({ payload }) => handler(payload?.paths ?? [], "over"));
    void events.listen<{ paths?: string[] }>("tauri://drag-over", () => handler([], "over"));
    void events.listen<unknown>("tauri://drag-leave", () => handler([], "leave"));
    void events.listen<{ paths?: string[] }>("tauri://drag-drop", ({ payload }) => handler(payload?.paths ?? [], "drop"));
  },
  onPackage: (handler) => {
    void tauri().event.listen<string>("package-open", ({ payload }) => handler(payload));
    void tauri()
      .core.invoke<string | null>("launch_package")
      .then((path) => {
        if (path) handler(path);
      });
  },
  installs: async () => (await tauri().core.invoke<RawInstall[]>("installs")).map(record),
  install: async (product, channel, progress, version, step) => {
    const stop = await tauri().event.listen<RawProgress>("install-progress", ({ payload }) => {
      if (payload.product === product && payload.channel === channel) progress(payload.total > 0 ? payload.have / payload.total : 0);
    });
    const unstep = await steps(product, channel, step);
    try {
      return record(await tauri().core.invoke<RawInstall>("install", { product, channel, url: catalogUrl(), allowUnsigned: allowUnsigned(), version: version ?? null }));
    } finally {
      stop();
      unstep();
    }
  },
  open: async (product, channel) => {
    await tauri().core.invoke<number>("open", { product, channel });
  },
  rollback: async (product, channel, step) => {
    const unstep = await steps(product, channel, step);
    try {
      return record(await tauri().core.invoke<RawInstall>("rollback", { product, channel }));
    } finally {
      unstep();
    }
  },
  remove: async (product, channel) => {
    await tauri().core.invoke<null>("remove", { product, channel });
  },
  preferences: () => tauri().core.invoke<Preferences>("preferences"),
  setPreferences: async (preferences) => {
    await tauri().core.invoke<null>("set_preferences", { preferences });
  },
  agentAccess: () => tauri().core.invoke<AgentAccess>("agent_access"),
  setAgentAccess: (choice) => tauri().core.invoke<AgentAccess>("set_agent_access", { choice }),
  siteUpcoming: (ask) => tauri().core.invoke<UpcomingView>("site_upcoming", { ask }),
  supporterCheck: (code, ask) => tauri().core.invoke<SupporterView>("supporter_check", { code, ask }),
  benchmarks: (ask, again) => tauri().core.invoke<import("../engine/types.ts").BenchmarksView>("benchmarks", { ask, again }),
  providerKeys: () => tauri().core.invoke<KeyState[]>("provider_keys"),
  setProviderKey: (provider, key) => tauri().core.invoke<KeyState[]>("provider_key_set", { provider, key }),
  clearProviderKey: (provider) => tauri().core.invoke<KeyState[]>("provider_key_clear", { provider }),
  templatesKept: () => tauri().core.invoke<import("../engine/types.ts").TemplatesView | null>("templates_kept"),
  templatesFetch: () => tauri().core.invoke<import("../engine/types.ts").TemplatesView>("templates_fetch"),
  templatesDownload: (id) => tauri().core.invoke<import("../engine/types.ts").TemplateDownload>("templates_download", { id }),
  templatesPreview: (path) => tauri().core.invoke<string>("templates_preview", { path }),
  templatesReveal: async (path) => {
    await tauri().core.invoke("templates_reveal", { path });
  },
  stockSources: () => tauri().core.invoke<StockSource[]>("stock_sources"),
  stockSearch: (source, kind, query, page) => tauri().core.invoke<StockPage>("stock_search", { source, kind, query, page }),
  stockPreview: (id, which) => tauri().core.invoke<string>("stock_preview", { id, which }),
  stockSave: async (id, progress) => {
    const stop = await tauri().event.listen<{ id: string; have: number; total: number }>("stock-progress", ({ payload }) => {
      if (payload.id === id) progress(payload.total > 0 ? payload.have / payload.total : 0);
    });
    try {
      return await tauri().core.invoke<SavedMedia>("stock_save", { id });
    } finally {
      stop();
    }
  },
  stockReveal: async (path) => {
    await tauri().core.invoke<null>("stock_reveal", { path });
  },
  fileText: (path) => tauri().core.invoke<TextFacts | null>("file_text", { path }),
  fileHash: (path) => tauri().core.invoke<FileHash>("file_hash", { path }),
  fileDownload: (path) => tauri().core.invoke<Downloaded>("file_download", { path }),
  fileDownloadReveal: async (path) => {
    await tauri().core.invoke<null>("file_download_reveal", { path });
  },
  autoUpdate: async (progress) => {
    const stop = await tauri().event.listen<RawProgress>("install-progress", ({ payload }) =>
      progress(payload.product, payload.channel, payload.total > 0 ? payload.have / payload.total : 0),
    );
    try {
      return await tauri().core.invoke<UpdateOutcome[]>("auto_update", { url: catalogUrl(), allowUnsigned: allowUnsigned() });
    } finally {
      stop();
    }
  },
  onLink: (handler) => {
    void tauri().event.listen<string>("deep-link", ({ payload }) => handler(payload));
    void tauri()
      .core.invoke<string | null>("launch_link")
      .then((link) => {
        if (link) handler(link);
      });
  },
  stillOpen: (product, channel) => tauri().core.invoke<number[]>("still_open", { product, channel }),
  openWeb: async (url) => {
    await tauri().core.invoke<null>("open_web", { url });
  },
  policy: () => tauri().core.invoke<PolicyView | null>("policy"),
  githubStatus: () => tauri().core.invoke<GithubStatus>("github_status"),
  githubStart: (share) => tauri().core.invoke<DeviceCode>("github_start", { share }),
  githubPoll: (deviceCode, interval) => tauri().core.invoke<GithubPoll>("github_poll", { deviceCode, interval }),
  githubSignOut: async () => {
    await tauri().core.invoke<null>("github_sign_out");
  },
  githubStartFork: () => tauri().core.invoke<DeviceCode>("github_start_fork"),
  githubFork: () => tauri().core.invoke<GithubFork>("github_fork"),
  shares: () => tauri().core.invoke<SharesView>("shares_view"),
  shareFolder: (folder, invite) => tauri().core.invoke<SyncReport>("share_folder", { folder, invite }),
  shareSend: (folder) => tauri().core.invoke<SyncReport>("share_send", { folder }),
  shareAccept: (id) => tauri().core.invoke<SyncReport>("share_accept", { id }),
  sharePull: (repo) => tauri().core.invoke<SyncReport>("share_pull", { repo }),
  publishFile: (file, remove) => tauri().core.invoke<PublishedFile>("publish_file", { file, remove }),
  filesScan: (query) => tauri().core.invoke<FilesScan>("files_scan", { query: query ?? null }),
  folderPick: () => tauri().core.invoke<string | null>("folder_pick"),
  appsFolder: () => tauri().core.invoke<AppsFolder>("apps_folder"),
  appsFolderPick: () => tauri().core.invoke<string | null>("apps_folder_pick"),
  appsFolderMove: (path) => tauri().core.invoke<AppsFolder>("apps_folder_move", { path }),
  places: () => tauri().core.invoke<PlaceView[]>("places"),
  placeCheck: (path) => tauri().core.invoke<string>("place_check", { path }),
  placeSet: (place, path) => tauri().core.invoke<PlaceView[]>("place_set", { place, path }),
  placePick: (place, product) => tauri().core.invoke<string | null>("place_pick", { place, product: product ?? null }),
  appFolder: (product) => tauri().core.invoke<AppFolderView>("app_folder", { product }),
  appFolderMove: (product, path) => tauri().core.invoke<AppFolderView>("app_folder_move", { product, path }),
  graphics: () => tauri().core.invoke<GraphicsView>("graphics"),
  folderAdd: async (path, keepVersions, create) => {
    await tauri().core.invoke("folder_add", { path, keepVersions, create });
  },
  folderRemove: async (path) => {
    await tauri().core.invoke("folder_remove", { path });
  },
  fileOpen: (path) => tauri().core.invoke<string>("file_open", { path }),
  fileVersions: (path, action, version) => tauri().core.invoke<FileVersion[]>("file_versions", { path, action: action ?? null, version: version ?? null }),
  storage: () => tauri().core.invoke<StorageView>("storage"),
  media: () => tauri().core.invoke<MediaView>("media_view", { url: catalogUrl(), allowUnsigned: allowUnsigned() }),
  mediaSave: (id, useTemplate) => tauri().core.invoke("media_save", { id, useTemplate, url: catalogUrl(), allowUnsigned: allowUnsigned() }),
  mediaRemove: async (id) => {
    await tauri().core.invoke("media_remove", { id });
  },
  mediaThumb: (url) => tauri().core.invoke<string>("media_thumb", { url }),
  filePreview: (path) => tauri().core.invoke<string>("file_preview", { path }),
  repair: (fix) => tauri().core.invoke<RepairReport>("repair", { url: catalogUrl(), allowUnsigned: allowUnsigned(), fix }),
  laterList: () => tauri().core.invoke<string[]>("later_list"),
  updateLater: (product, channel, on) => tauri().core.invoke<string[]>("update_later", { product, channel, on }),
  closesFirst: (product, channel) => tauri().core.invoke<number[]>("closes_first", { product, channel, url: catalogUrl(), allowUnsigned: allowUnsigned() }),
  webPlan: (url) => tauri().core.invoke<WebPlan>("web_plan", { url }),
  webFetch: (url) => tauri().core.invoke<{ saved: string; product: string; opened_with: string | null }>("web_fetch", { url }),
  learn: () => tauri().core.invoke<LearnView>("learn_view", { url: catalogUrl(), allowUnsigned: allowUnsigned() }),
  learnMark: async (id, step, done, reset) => {
    await tauri().core.invoke("learn_mark", { id, step, done, reset, url: catalogUrl(), allowUnsigned: allowUnsigned() });
  },
  assistantAgents: () => tauri().core.invoke<AssistantAgent[]>("assistant_agents"),
  assistantAsk: (client, question) => tauri().core.invoke<{ client: string; answer: string }>("assistant_ask", { client, question, url: catalogUrl(), allowUnsigned: allowUnsigned() }),
  modelProviders: () => tauri().core.invoke("model_providers"),
  modelProvidersSet: (providers, assistant) => tauri().core.invoke("model_providers_set", { providers, assistant }),
  modelKeySet: (id, key) => tauri().core.invoke("model_key_set", { id, key }),
  modelKeyClear: (id) => tauri().core.invoke("model_key_clear", { id }),
  modelList: (id) => tauri().core.invoke("model_list", { id }),
  modelAsk: (question, provider) => tauri().core.invoke<{ client: string; answer: string }>("model_ask", { question, provider, url: catalogUrl(), allowUnsigned: allowUnsigned() }),
  ollamaFound: () => tauri().core.invoke<boolean>("ollama_found"),
  titlebarSet: (desktop) => tauri().core.invoke<string>("titlebar_set", { desktop }),
  menuSet: async (entries) => {
    await tauri().core.invoke("menu_set", { entries });
  },
  onMenu: (handler) => {
    void tauri().event.listen<string>("menu-command", ({ payload }) => handler(payload));
  },
  fonts: () => tauri().core.invoke<FontsView>("fonts_view", { url: catalogUrl(), allowUnsigned: allowUnsigned() }),
  fontInstall: async (id, style) => {
    await tauri().core.invoke("font_install", { id, style: style ?? null, url: catalogUrl(), allowUnsigned: allowUnsigned() });
  },
  fontWeb: (source) => tauri().core.invoke("font_web", { source }),
  fontWebFamily: (source, id) => tauri().core.invoke("font_web_family", { source, id }),
  fontWebPreview: (source, id, weight, italic) => tauri().core.invoke<string>("font_web_preview", { source, id, weight, italic }),
  fontWebInstall: async (source, id) => {
    await tauri().core.invoke("font_web_install", { source, id });
  },
  fontPick: () => tauri().core.invoke<string | null>("font_pick"),
  fontAdd: async (path, rightsConfirmed) => {
    await tauri().core.invoke("font_add", { path, rightsConfirmed });
  },
  fontRemove: async (family, style) => {
    await tauri().core.invoke("font_remove", { family, style: style ?? null });
  },
  appAgents: (product, channel) => tauri().core.invoke<AgentsView>("app_agents", { product, channel }),
  appMcpCheck: (product, channel) => tauri().core.invoke<import("../engine/types.ts").McpCheck>("app_mcp_check", { product, channel }),
  connectAgents: async (product, channel, disconnect) => (await tauri().core.invoke<{ clients: AgentClient[] }>("connect_agents", { product, channel, disconnect })).clients,
  ownAgents: async () => (await tauri().core.invoke<{ clients: import("../engine/types.ts").OwnAgent[] }>("own_agents")).clients,
  connectOwn: async (client, disconnect) => (await tauri().core.invoke<{ clients: import("../engine/types.ts").OwnAgent[] }>("connect_own", { client, disconnect })).clients,
  desktopEntry: () => tauri().core.invoke<import("../engine/types.ts").DesktopEntry>("desktop_entry_status"),
  setDesktopEntry: (on) => tauri().core.invoke<string>("desktop_entry_set", { on }),
};
