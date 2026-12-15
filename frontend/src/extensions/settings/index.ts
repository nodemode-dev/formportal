import type { AgentAccess, AgentChoice, AppsFolder, Os, Source } from "../../engine/types.ts";
import { t } from "../../i18n/index.ts";
import { pickBridge } from "../../bridge/index.ts";
import { CATALOG_KEY, UNSIGNED_KEY } from "../../bridge/tauri.ts";
import type { Extension } from "../registry.ts";
import { localDay } from "../versions/index.ts";
import { wireNotices } from "./notices.ts";

const OS: Record<Os, string> = { macos: "macOS", windows: "Windows", linux: "Linux", android: "Android", other: "Unknown" };
const ARCH: Record<string, string> = { arm64: "ARM64", x86_64: "x86-64" };
const SOURCE: Record<Source, string> = {
  none: "Catalogue not loaded",
  fixture: "Sample catalogue bundled with this build",
  live: "Catalogue from formai.tools, signature checked",
};

export const settings: Extension = {
  id: "settings",
  setup(engine) {
    const field = (name: string) => document.querySelector<HTMLElement>(`[data-setting='${name}']`);
    const platform = field("platform");
    const sources = Array.from(document.querySelectorAll<HTMLElement>("[data-setting='source']"));
    const generated = field("generated");

    const packageRows = Array.from(document.querySelectorAll<HTMLElement>("[data-linux-package-row]"));
    const packageField = document.querySelector<HTMLSelectElement>("[data-linux-package]");
    engine.on("prefs", ({ prefs }) => {
      const chosen = prefs.linux_package ?? "auto";
      if (packageField && packageField.value !== chosen) packageField.value = chosen;
    });
    packageField?.addEventListener("change", () => void engine.dispatch("prefs.set", { linux_package: packageField.value }));

    engine.on("platform", ({ platform: p }) => {
      for (const row of packageRows) if (row.hidden !== (p.os !== "linux")) row.hidden = p.os !== "linux";
      if (platform) platform.textContent = `${OS[p.os]}, ${ARCH[p.arch] ?? p.arch}`;
      const folder = field("folder");
      const where: Record<Os, string> = {
        macos: "~/Library/Application Support/studio.formai.portal",
        windows: "%LOCALAPPDATA%\\FormPortal",
        linux: "~/.local/share/formportal",
        android: "Android installs each app itself",
        other: "",
      };
      if (folder && !folder.textContent) folder.textContent = where[p.os];
      void pickBridge().appsFolder().then((view) => showAppsFolder(view), () => undefined);
    });

    const appsChange = document.querySelector<HTMLButtonElement>("[data-apps-folder-change]");
    const appsDefault = document.querySelector<HTMLButtonElement>("[data-apps-folder-default]");
    const appsStatus = document.querySelector<HTMLElement>("[data-apps-folder-status]");
    const appsIdle = appsStatus?.textContent ?? "";
    const sayApps = (text: string) => {
      if (appsStatus && appsStatus.textContent !== text) appsStatus.textContent = text;
    };
    const showAppsFolder = (view: AppsFolder) => {
      const folder = field("folder");
      if (folder && folder.textContent !== view.path) folder.textContent = view.path;
      if (appsDefault && appsDefault.hidden === view.custom) appsDefault.hidden = !view.custom;
    };
    const moveApps = async (path: string | null) => {
      if (appsChange) appsChange.disabled = true;
      if (appsDefault) appsDefault.disabled = true;
      sayApps(t("Moving the apps. This can take a while across drives."));
      try {
        showAppsFolder(await pickBridge().appsFolderMove(path));
        sayApps(appsIdle);
      } catch (e) {
        sayApps(t("The apps were not moved: {why}", { why: String(e instanceof Error ? e.message : e) }));
      } finally {
        if (appsChange) appsChange.disabled = false;
        if (appsDefault) appsDefault.disabled = false;
      }
    };
    appsChange?.addEventListener("click", () => {
      void pickBridge().appsFolderPick().then((path) => (path ? moveApps(path) : undefined), () => undefined);
    });
    appsDefault?.addEventListener("click", () => void moveApps(null));
    const appsInput = document.querySelector<HTMLInputElement>("[data-apps-folder-input]");
    const appsUse = document.querySelector<HTMLButtonElement>("[data-apps-folder-use]");
    const useTyped = () => {
      const typed = appsInput?.value.trim() ?? "";
      if (!typed) return;
      void pickBridge()
        .placeCheck(typed)
        .then(
          async (path) => {
            await moveApps(path);
            if (appsInput && appsStatus?.textContent === appsIdle) appsInput.value = "";
          },
          (e) => sayApps(t("The apps were not moved: {why}", { why: String(e instanceof Error ? e.message : e) })),
        );
    };
    appsUse?.addEventListener("click", useTyped);
    appsInput?.addEventListener("keydown", (e) => {
      if (e.key === "Enter") useTyped();
    });
    window.addEventListener("formportal-apps-folder", () => void pickBridge().appsFolder().then((view) => showAppsFolder(view), () => undefined));
    engine.on("source", ({ source: s, generated: when }) => {
      document.documentElement.setAttribute("data-source", s);
      for (const source of sources) if (source.textContent !== SOURCE[s]) source.textContent = SOURCE[s];
      if (generated) generated.textContent = when ? localDay(when) : "";
    });

    const address = document.querySelector<HTMLInputElement>("[data-setting-input='catalog']");
    const unsigned = document.querySelector<HTMLInputElement>("[data-setting-input='unsigned']");
    const keep = (key: string, value: string) => {
      try {
        if (value) localStorage.setItem(key, value);
        else localStorage.removeItem(key);
      } catch {
        engine.setNotice(t("This choice could not be saved on this computer."));
      }
    };
    try {
      if (address) address.value = localStorage.getItem(CATALOG_KEY) ?? "";
      if (unsigned) unsigned.checked = localStorage.getItem(UNSIGNED_KEY) === "yes";
    } catch {
      engine.setNotice("");
    }
    const checkButton = document.querySelector<HTMLButtonElement>("[data-self-check]");
    const installButton = document.querySelector<HTMLButtonElement>("[data-self-install]");
    const selfStatus = document.querySelector<HTMLElement>("[data-self-status]");
    const say = (text: string) => {
      if (selfStatus && selfStatus.textContent !== text) selfStatus.textContent = text;
    };
    const updatesSub = document.querySelector("[data-updates-all]")?.parentElement?.querySelector<HTMLElement>(".sub") ?? null;
    const updatesGet = document.createElement("button");
    updatesGet.type = "button";
    updatesGet.className = "toast-act";
    updatesGet.hidden = true;
    updatesGet.addEventListener("click", () => void engine.dispatch("self.install"));
    updatesSub?.append(" ", updatesGet);
    engine.on("self", ({ status, installable, label }) => {
      say(status);
      for (const button of [installButton, updatesGet]) {
        if (!button) continue;
        if (label && button.textContent !== label) button.textContent = label;
        if (button.hidden === installable) button.hidden = !installable;
      }
    });
    checkButton?.addEventListener("click", () => void engine.dispatch("self.check"));
    installButton?.addEventListener("click", () => void engine.dispatch("self.install"));

    const prefBoxes = Array.from(document.querySelectorAll<HTMLInputElement>("[data-pref]"));
    engine.on("prefs", ({ prefs }) => {
      for (const box of prefBoxes) {
        const on = Boolean(prefs[box.dataset.pref as "auto_update" | "auto_update_beta" | "only_when_closed" | "notices" | "keep_previous" | "open_at_login" | "ask_site"]);
        if (box.checked !== on) box.checked = on;
      }
    });
    for (const box of prefBoxes) box.addEventListener("change", () => void engine.dispatch("prefs.set", { [box.dataset.pref ?? ""]: box.checked }));

    const accessField = document.querySelector<HTMLSelectElement>("[data-agent-access]");
    const accessNote = document.querySelector<HTMLElement>("[data-agent-access-note]");
    const showAccess = (view: AgentAccess) => {
      if (accessField && accessField.value !== view.stored) accessField.value = view.stored;
      const words = view.seal_broken
        ? t("The saved agent permission was changed outside FormPortal, so it is back to Ask.")
        : view.seal === "unavailable" && view.stored === "allowed"
          ? t("The system keychain is not available, so outside agents are asked as if this were Ask.")
          : " ";
      if (accessNote && accessNote.textContent !== words) accessNote.textContent = words;
    };
    const bridge = pickBridge();
    void bridge.agentAccess().then(showAccess, () => undefined);
    accessField?.addEventListener("change", () => {
      const choice = accessField.value as AgentChoice;
      bridge.setAgentAccess(choice).then(showAccess, () => engine.setNotice(t("This choice could not be saved on this computer.")));
    });

    const managedRow = document.querySelector<HTMLElement>("[data-managed]");
    const LOCKS: Record<string, string> = {
      catalog: "the catalogue address",
      allow_unsigned: "unsigned catalogues refused",
      auto_update: "automatic updates",
      auto_update_beta: "automatic beta updates",
      only_when_closed: "updating only apps that are not open",
      keep_previous: "keeping the version before",
    };
    engine.on("policy", ({ policy }) => {
      document.documentElement.toggleAttribute("data-policy", policy !== null);
      document.documentElement.toggleAttribute("data-no-extensions", policy !== null && !policy.extensions);
      if (managedRow && managedRow.hidden === (policy !== null)) managedRow.hidden = policy === null;
      const locked = new Set(policy?.locked ?? []);
      for (const box of prefBoxes) {
        const on = locked.has(box.dataset.pref ?? "");
        if (box.disabled !== on) box.disabled = on;
        box.title = on ? "Set by your organisation" : "";
      }
      for (const own of document.querySelectorAll<HTMLInputElement>("[data-auto]")) {
        const off = locked.has("per_app");
        if (own.disabled !== off) own.disabled = off;
      }
      if (address) {
        address.disabled = locked.has("catalog");
        if (policy?.catalog && address.value !== policy.catalog) address.value = policy.catalog;
      }
      if (unsigned) {
        unsigned.disabled = locked.has("allow_unsigned");
        if (unsigned.disabled && unsigned.checked) unsigned.checked = false;
      }
      if (!policy) return;
      const names = (ids: string[]) => ids.map((id) => engine.name(id)).join(", ");
      const fixed = Array.from(locked).filter((k) => k in LOCKS).map((k) => LOCKS[k]);
      const parts = [
        fixed.length ? `Fixed: ${fixed.join("; ")}.` : "",
        policy.apps ? `Apps allowed: ${names(policy.apps)}.` : "",
        policy.channels ? `Builds allowed: ${policy.channels.join(", ")}.` : "",
        !policy.extensions ? "Extensions are turned off." : !policy.sideload ? "Extensions from a file are not allowed." : "",
      ].filter(Boolean);
      const head = `By ${policy.managed_by ?? "your organisation"}, through ${policy.path}${policy.system ? "" : " (a test policy from FORMPORTAL_POLICY)"}.`;
      const managed = field("managed");
      const detail = field("managed-detail");
      if (managed && managed.textContent !== head) managed.textContent = head;
      const rest = parts.join(" ");
      if (detail && detail.textContent !== rest) detail.textContent = rest;
    });
    address?.addEventListener("change", () => {
      keep(CATALOG_KEY, address.value.trim());
      void engine.dispatch("catalog.load");
    });
    unsigned?.addEventListener("change", () => {
      keep(UNSIGNED_KEY, unsigned.checked ? "yes" : "");
      void engine.dispatch("catalog.load");
    });
    wireNotices(bridge);
  },
};
