import type { Engine } from "./engine/index.ts";
import { lookMode, LOOKS } from "./extensions/theme/looks.ts";
import { t } from "./i18n/index.ts";

export type MenuName = "File" | "Edit" | "View" | "Go" | "Window" | "Help";

export const MENUS: MenuName[] = ["File", "Edit", "View", "Go", "Window", "Help"];

export interface Command {
  id: string;
  label: string;
  menu: MenuName;
  keys?: string;
  bind?: boolean;
  separator?: boolean;
  desktopOnly?: boolean;
  heading?: boolean;
  enabled?: () => boolean;
  checked?: () => boolean;
  run: (engine: Engine) => void;
}

const HELP = "https://github.com/nodemode-dev/formportal/tree/main/.docs/wiki";

const click = (selector: string) => () => document.querySelector<HTMLElement>(selector)?.click();
const edit = (name: string) => () => {
  document.execCommand(name);
};
const typing = () => {
  const el = document.activeElement;
  return el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement || (el instanceof HTMLElement && el.isContentEditable);
};
const go = (route: string) => (engine: Engine) => void engine.dispatch("route.go", route);

const themed = (label: string, mode: string): Command => ({
  id: `view.theme.${mode}`,
  label,
  menu: "View",
  checked: () => document.querySelector(`[data-theme-set="${mode}"]`)?.getAttribute("aria-pressed") === "true",
  run: (e) => void e.dispatch("theme.set", mode),
});

interface TauriWindow {
  minimize(): Promise<void>;
  toggleMaximize(): Promise<void>;
  close(): Promise<void>;
  isMaximized(): Promise<boolean>;
}

export const currentWindow = (): TauriWindow | null => {
  const api = (window as unknown as { __TAURI__?: { window?: { getCurrentWindow(): TauriWindow } } }).__TAURI__;
  return api?.window?.getCurrentWindow() ?? null;
};

export const commands = (): Command[] => [
  { id: "file.prefs", label: t("Preferences..."), menu: "File", keys: "CmdOrCtrl+,", bind: true, run: (e) => void e.dispatch("prefs.open") },
  { id: "file.updateAll", label: t("Update all apps"), menu: "File", run: (e) => void e.dispatch("app.updateAll") },
  { id: "file.selfCheck", label: t("Check for a newer FormPortal"), menu: "File", run: (e) => void e.dispatch("self.check") },
  { id: "file.quit", label: t("Quit FormPortal"), menu: "File", keys: "CmdOrCtrl+Q", bind: true, separator: true, desktopOnly: true, run: () => void currentWindow()?.close() },
  { id: "edit.undo", label: t("Undo"), menu: "Edit", keys: "CmdOrCtrl+Z", enabled: typing, run: edit("undo") },
  { id: "edit.redo", label: t("Redo"), menu: "Edit", keys: "CmdOrCtrl+Shift+Z", enabled: typing, run: edit("redo") },
  { id: "edit.cut", label: t("Cut"), menu: "Edit", keys: "CmdOrCtrl+X", separator: true, enabled: typing, run: edit("cut") },
  { id: "edit.copy", label: t("Copy"), menu: "Edit", keys: "CmdOrCtrl+C", run: edit("copy") },
  { id: "edit.paste", label: t("Paste"), menu: "Edit", keys: "CmdOrCtrl+V", enabled: typing, run: edit("paste") },
  { id: "edit.selectAll", label: t("Select All"), menu: "Edit", keys: "CmdOrCtrl+A", run: edit("selectAll") },
  { id: "edit.find", label: t("Search Form apps"), menu: "Edit", keys: "CmdOrCtrl+K", separator: true, run: () => document.querySelector<HTMLInputElement>("[data-search]")?.focus() },
  { id: "view.zoomIn", label: t("Zoom In"), menu: "View", keys: "CmdOrCtrl+=", run: (e) => void e.dispatch("view.zoomIn") },
  { id: "view.zoomOut", label: t("Zoom Out"), menu: "View", keys: "CmdOrCtrl+-", run: (e) => void e.dispatch("view.zoomOut") },
  { id: "view.zoomReset", label: t("Actual Size"), menu: "View", keys: "CmdOrCtrl+0", run: (e) => void e.dispatch("view.zoomReset") },
  { id: "view.reload", label: t("Reload the catalogue"), menu: "View", keys: "F5", bind: true, separator: true, run: (e) => void e.dispatch("catalog.load") },
  { id: "view.appearance", label: t("Appearance"), menu: "View", separator: true, heading: true, run: () => {} },
  themed(t("Match the system"), "system"),
  themed(t("Dark"), "dark"),
  themed(t("Light"), "light"),
  themed(t("AMOLED Black"), "amoled"),
  { id: "view.themes", label: t("Form family themes"), menu: "View", separator: true, heading: true, run: () => {} },
  ...LOOKS.map((look) => themed(look.label, lookMode(look))),
  { id: "go.home", label: t("Home"), menu: "Go", run: go("home") },
  { id: "go.apps", label: t("Apps"), menu: "Go", run: go("apps") },
  { id: "go.updates", label: t("Updates"), menu: "Go", run: go("updates") },
  { id: "go.files", label: t("Files"), menu: "Go", run: go("files") },
  { id: "go.fonts", label: t("Fonts"), menu: "Go", run: go("fonts") },
  { id: "go.stock", label: t("Stock & templates"), menu: "Go", run: go("stock") },
  { id: "go.extensions", label: t("Extensions"), menu: "Go", run: go("extensions") },
  { id: "go.benchmarks", label: t("Benchmarks"), menu: "Go", run: go("benchmarks") },
  { id: "go.learn", label: t("Learn"), menu: "Go", run: go("learn") },
  { id: "window.minimize", label: t("Minimise"), menu: "Window", keys: "CmdOrCtrl+M", desktopOnly: true, run: () => void currentWindow()?.minimize() },
  { id: "window.maximize", label: t("Maximise or restore"), menu: "Window", desktopOnly: true, run: () => void currentWindow()?.toggleMaximize() },
  { id: "window.notifications", label: t("Notifications"), menu: "Window", separator: true, run: click("[data-bell]") },
  { id: "help.wiki", label: t("FormPortal help"), menu: "Help", run: (e) => void e.dispatch("web.open", HELP) },
  { id: "help.ask", label: t("Ask your agent..."), menu: "Help", run: click("[data-ask-open]") },
  { id: "help.about", label: t("About FormPortal"), menu: "Help", separator: true, run: (e) => void e.dispatch("prefs.open", "about") },
];

export const shown = (keys: string, mac: boolean): string => (mac ? keys.replace("CmdOrCtrl+", "Cmd+") : keys.replace("CmdOrCtrl+", "Ctrl+"));

export const matches = (keys: string, event: KeyboardEvent, mac: boolean): boolean => {
  const parts = keys.split("+");
  const key = parts.pop() ?? "";
  const want = new Set(parts);
  const primary = mac ? event.metaKey : event.ctrlKey;
  if (want.has("CmdOrCtrl") !== primary) return false;
  if (want.has("Shift") !== event.shiftKey || want.has("Alt") !== event.altKey) return false;
  return event.key.toLowerCase() === key.toLowerCase();
};
