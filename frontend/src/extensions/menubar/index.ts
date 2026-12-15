import { commands, currentWindow, matches, MENUS, shown, type Command, type MenuName } from "../../commands.ts";
import { t } from "../../i18n/index.ts";
import { pickBridge } from "../../bridge/index.ts";
import type { Extension } from "../registry.ts";

const MENU_LABELS: Record<MenuName, string> = { File: "File", Edit: "Edit", View: "View", Go: "Go", Window: "Window", Help: "Help" };

const mode = () => document.documentElement.getAttribute("data-titlebar") ?? "";

export const menubar: Extension = {
  id: "menubar",
  setup(engine) {
    const bridge = pickBridge();
    const list = commands();
    const byId = new Map(list.map((c) => [c.id, c]));
    const mac = mode() === "mac";
    const run = (command: Command | undefined) => {
      if (command && (command.enabled?.() ?? true)) command.run(engine);
    };

    if (mac) {
      void bridge.menuSet?.(list.map((c) => ({ id: c.id, label: c.label, menu: c.menu, menu_label: t(MENU_LABELS[c.menu]), accelerator: c.keys ?? null, enabled: true, separator: Boolean(c.separator) })));
      bridge.onMenu?.((id) => run(byId.get(id)));
      return;
    }

    const drawn = mode() === "own" || mode() === "desktop" || mode() === "android";
    if (!drawn) return;
    const android = mode() === "android";
    const bar = document.querySelector<HTMLElement>("[data-menubar]");
    const controls = document.querySelector<HTMLElement>("[data-winctl]");
    if (!bar || !controls) return;
    const usable = list.filter((c) => !(android && c.desktopOnly));
    const groups: [string, Command[]][] = MENUS.map((m) => [t(MENU_LABELS[m]), usable.filter((c) => c.menu === m)] as [string, Command[]]).filter(([, items]) => items.length > 0);

    const heads: HTMLButtonElement[] = [];
    const pops: HTMLElement[] = [];
    let open = -1;

    const close = () => {
      if (open < 0) return;
      pops[open].hidden = true;
      heads[open].setAttribute("aria-expanded", "false");
      open = -1;
    };
    const show = (index: number, focus: boolean) => {
      if (open === index) return;
      close();
      open = index;
      const pop = pops[index];
      for (const item of pop.querySelectorAll<HTMLButtonElement>("[data-command]")) {
        const off = !(byId.get(item.dataset.command ?? "")?.enabled?.() ?? true);
        if (item.disabled !== off) item.disabled = off;
      }
      if (android) {
        const at = heads[index].getBoundingClientRect();
        pop.style.insetBlockStart = `${Math.round(at.bottom + 4)}px`;
        pop.style.insetInlineStart = `${Math.round(Math.max(4, Math.min(at.left, window.innerWidth - pop.offsetWidth - 4)))}px`;
      }
      pop.hidden = false;
      heads[index].setAttribute("aria-expanded", "true");
      if (focus) pop.querySelector<HTMLButtonElement>("[data-command]:not(:disabled)")?.focus();
    };

    groups.forEach(([label, items], index) => {
      const wrap = document.createElement("div");
      wrap.className = "menubar-menu";
      const head = document.createElement("button");
      head.type = "button";
      head.className = "menubar-head";
      head.setAttribute("role", "menuitem");
      head.setAttribute("aria-haspopup", "menu");
      head.setAttribute("aria-expanded", "false");
      head.textContent = label;
      const pop = document.createElement("div");
      pop.className = "menu-pop";
      pop.setAttribute("role", "menu");
      pop.hidden = true;
      for (const command of items) {
        if (command.separator && pop.childElementCount > 0) {
          const line = document.createElement("hr");
          line.className = "menu-sep";
          pop.append(line);
        }
        const item = document.createElement("button");
        item.type = "button";
        item.className = "menu-item";
        item.setAttribute("role", "menuitem");
        item.dataset.command = command.id;
        const text = document.createElement("span");
        text.textContent = command.label;
        item.append(text);
        if (command.keys && !android) {
          const keys = document.createElement("span");
          keys.className = "menu-keys";
          keys.textContent = shown(command.keys, false);
          item.append(keys);
        }
        item.addEventListener("click", () => {
          close();
          run(command);
        });
        pop.append(item);
      }
      head.addEventListener("click", () => (open === index ? close() : show(index, false)));
      head.addEventListener("mouseenter", () => {
        if (open >= 0 && open !== index) show(index, false);
      });
      wrap.append(head, pop);
      bar.append(wrap);
      heads.push(head);
      pops.push(pop);
    });

    bar.addEventListener("keydown", (event) => {
      if (open < 0) return;
      const items = Array.from(pops[open].querySelectorAll<HTMLButtonElement>("[data-command]:not(:disabled)"));
      const at = items.indexOf(document.activeElement as HTMLButtonElement);
      if (event.key === "Escape") {
        const head = heads[open];
        close();
        head.focus();
      } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        const step = event.key === "ArrowDown" ? 1 : -1;
        items[(at + step + items.length) % items.length]?.focus();
      } else if (event.key === "ArrowRight" || event.key === "ArrowLeft") {
        const step = event.key === "ArrowRight" ? 1 : -1;
        show((open + step + heads.length) % heads.length, true);
        heads[open]?.focus();
      } else {
        return;
      }
      event.preventDefault();
    });
    document.addEventListener("pointerdown", (event) => {
      if (open >= 0 && !bar.contains(event.target as Node)) close();
    });
    window.addEventListener("blur", close);
    document.addEventListener("keydown", (event) => {
      if (event.defaultPrevented) return;
      const hit = usable.find((c) => c.bind && c.keys && matches(c.keys, event, false));
      if (!hit) return;
      event.preventDefault();
      run(hit);
    });

    const linux = /Linux/.test(navigator.userAgent) && !android;
    const row = document.querySelector<HTMLElement>("[data-titlebar-row]");
    const toggle = document.querySelector<HTMLInputElement>("[data-desktop-titlebar]");
    if (linux && row && toggle && bridge.titlebarSet) {
      row.hidden = false;
      toggle.checked = mode() === "desktop";
      toggle.addEventListener("change", () => {
        const want = toggle.checked;
        bridge.titlebarSet?.(want).then(
          (next) => {
            if (mode() !== next) document.documentElement.setAttribute("data-titlebar", next);
          },
          (e) => {
            toggle.checked = !want;
            engine.setNotice(e instanceof Error ? e.message : String(e), "fault", "system");
          },
        );
      });
    }
    if (android) return;
    const win = currentWindow();
    const maxButton = controls.querySelector<HTMLButtonElement>("[data-win='maximize']");
    const mark = () => {
      void win?.isMaximized().then((on) => {
        const want = on ? "true" : "false";
        if (controls.dataset.maximized !== want) controls.dataset.maximized = want;
        const label = on ? t("Restore") : t("Maximise");
        if (maxButton && maxButton.title !== label) {
          maxButton.title = label;
          maxButton.setAttribute("aria-label", label);
        }
      });
    };
    controls.querySelector("[data-win='minimize']")?.addEventListener("click", () => void win?.minimize());
    maxButton?.addEventListener("click", () => void win?.toggleMaximize().then(mark));
    controls.querySelector("[data-win='close']")?.addEventListener("click", () => void win?.close());
    let pending = 0;
    window.addEventListener("resize", () => {
      window.clearTimeout(pending);
      pending = window.setTimeout(mark, 120);
    });
    mark();
  },
};
