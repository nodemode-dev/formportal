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
      void bridge.menuSet?.(list.map((c) => ({ id: c.id, label: c.label, menu: c.menu, menu_label: t(MENU_LABELS[c.menu]), accelerator: c.keys ?? null, enabled: !c.heading, separator: Boolean(c.separator) })));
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
    const lists: HTMLElement[] = [];
    let open = -1;
    let back: HTMLElement | null = null;
    let barBack: HTMLElement | null = null;
    let altLone = false;
    let typed = "";
    let typedAt = 0;

    const more = (index: number, instant = false) => {
      const pop = pops[index];
      const list = lists[index];
      if (instant) pop.toggleAttribute("data-still", true);
      pop.toggleAttribute("data-more", !pop.hidden && list.scrollHeight - list.clientHeight - list.scrollTop > 1);
      if (instant) {
        void getComputedStyle(pop.lastElementChild ?? pop).opacity;
        pop.toggleAttribute("data-still", false);
      }
    };
    const close = (refocus = true) => {
      if (open < 0) return;
      const inside = pops[open].contains(document.activeElement);
      pops[open].hidden = true;
      heads[open].setAttribute("aria-expanded", "false");
      open = -1;
      const to = back;
      back = null;
      if (refocus && inside && to?.isConnected) to.focus();
    };
    const items = (index: number) => Array.from(pops[index].querySelectorAll<HTMLButtonElement>("[data-command]:not(:disabled)"));
    const show = (index: number, focus: boolean) => {
      if (open === index) return;
      const from = document.activeElement;
      const kept = back ?? (focus && from instanceof HTMLElement && !from.closest(".menu-pop") ? from : null);
      close(false);
      open = index;
      back = kept;
      const pop = pops[index];
      for (const item of pop.querySelectorAll<HTMLButtonElement>("[data-command]")) {
        const command = byId.get(item.dataset.command ?? "");
        const off = !(command?.enabled?.() ?? true);
        if (item.disabled !== off) item.disabled = off;
        if (command?.checked) item.setAttribute("aria-checked", String(command.checked()));
      }
      const at = heads[index].getBoundingClientRect();
      const top = Math.round(at.bottom + 4);
      pop.style.visibility = "hidden";
      pop.hidden = false;
      pop.style.maxBlockSize = `${Math.max(0, Math.min(Math.floor(window.innerHeight * 0.75), window.innerHeight - top - 4))}px`;
      lists[index].scrollTop = 0;
      pop.style.insetBlockStart = `${top}px`;
      pop.style.insetInlineStart = `${Math.round(Math.max(4, Math.min(at.left, window.innerWidth - pop.offsetWidth - 4)))}px`;
      more(index, true);
      pop.style.visibility = "";
      heads[index].setAttribute("aria-expanded", "true");
      if (focus) items(index)[0]?.focus();
    };

    groups.forEach(([label, entries], index) => {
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
      const rows = document.createElement("div");
      rows.className = "menu-rows";
      rows.setAttribute("role", "none");
      rows.addEventListener("scroll", () => more(index), { passive: true });
      const pill = document.createElement("div");
      pill.className = "menu-pill";
      pill.setAttribute("aria-hidden", "true");
      pill.innerHTML = '<svg viewBox="0 0 12 8"><path d="M1.5 1.5 6 6l4.5-4.5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>';
      pop.append(rows, pill);
      for (const command of entries) {
        if (command.separator && rows.childElementCount > 0) {
          const line = document.createElement("hr");
          line.className = "menu-sep";
          rows.append(line);
        }
        if (command.heading) {
          const title = document.createElement("div");
          title.className = "menu-head";
          title.setAttribute("role", "presentation");
          title.textContent = command.label;
          rows.append(title);
          continue;
        }
        const item = document.createElement("button");
        item.type = "button";
        item.className = "menu-item";
        item.setAttribute("role", command.checked ? "menuitemradio" : "menuitem");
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
        if (command.checked) item.insertAdjacentHTML("beforeend", '<svg class="menu-tick" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2 6.5 4.8 9.2 10 3.2"/></svg>');
        item.addEventListener("click", () => {
          close();
          run(command);
        });
        rows.append(item);
      }
      head.addEventListener("pointerdown", (event) => {
        if (android || event.button !== 0) return;
        event.preventDefault();
        if (open === index) close();
        else show(index, false);
      });
      head.addEventListener("click", (event) => {
        if (!android && event.detail > 0) return;
        if (open === index) close();
        else show(index, event.detail === 0);
      });
      head.addEventListener("mouseenter", () => {
        if (open >= 0 && open !== index) show(index, false);
      });
      wrap.append(head, pop);
      bar.append(wrap);
      heads.push(head);
      pops.push(pop);
      lists.push(rows);
    });

    const root = document.documentElement;
    const asking = () => Boolean(document.querySelector("dialog[open], [aria-modal='true']:not([hidden])"));
    const first = (index: number) => (heads[index].textContent ?? "").trim().charAt(0).toLowerCase();
    const lone = (on: boolean) => {
      altLone = on;
      root.toggleAttribute("data-mnemonics", on);
    };
    const keyClosed = (event: KeyboardEvent): boolean => {
      if (event.ctrlKey || event.metaKey || asking()) return false;
      const at = heads.indexOf(document.activeElement as HTMLButtonElement);
      if (at >= 0 && !event.altKey && !event.shiftKey) {
        const go = event.key === "ArrowRight" ? at + 1 : event.key === "ArrowLeft" ? at - 1 : event.key === "Home" ? 0 : event.key === "End" ? heads.length - 1 : null;
        if (go !== null) {
          heads[(go + heads.length) % heads.length].focus();
          return true;
        }
        if (["ArrowDown", "ArrowUp", "Enter", " "].includes(event.key)) {
          show(at, true);
          return true;
        }
        if (event.key === "Escape") {
          const to = barBack;
          barBack = null;
          if (to?.isConnected && to !== document.body) to.focus();
          else heads[at].blur();
          return true;
        }
        const hit = event.key.length === 1 ? heads.findIndex((_, i) => first(i) === event.key.toLowerCase()) : -1;
        if (hit >= 0) {
          show(hit, true);
          return true;
        }
      }
      if (event.key === "F10" && !event.altKey && !event.shiftKey) {
        show(0, true);
        return true;
      }
      if (!event.altKey || event.shiftKey || !/^Key[A-Z]$/.test(event.code)) return false;
      const hit = heads.findIndex((_, i) => first(i) === event.code.slice(3).toLowerCase());
      if (hit < 0) return false;
      show(hit, true);
      return true;
    };
    const keyOpen = (event: KeyboardEvent): boolean => {
      if (event.ctrlKey || event.metaKey || event.altKey) return false;
      const rows = items(open);
      const at = rows.indexOf(document.activeElement as HTMLButtonElement);
      const go = event.key === "ArrowDown" ? at + 1 : event.key === "ArrowUp" ? (at < 0 ? -1 : at - 1) : event.key === "Home" ? 0 : event.key === "End" ? -1 : null;
      if (go !== null) {
        if (rows.length) rows[(go + rows.length) % rows.length].focus();
        return true;
      }
      if (event.key === "ArrowRight" || event.key === "ArrowLeft") {
        show((open + (event.key === "ArrowRight" ? 1 : -1) + heads.length) % heads.length, true);
        return true;
      }
      if (event.key === "Escape" || event.key === "Tab") {
        close();
        return true;
      }
      if ((event.key === "Enter" || event.key === " ") && at >= 0) {
        rows[at].click();
        return true;
      }
      if (event.key.length !== 1 || !/\S/.test(event.key) || event.shiftKey) return false;
      const now = performance.now();
      typed = now - typedAt < 700 ? typed + event.key.toLowerCase() : event.key.toLowerCase();
      typedAt = now;
      const from = typed.length === 1 ? at + 1 : Math.max(0, at);
      const hit = rows.map((_, k) => rows[(from + k) % rows.length]).find((row) => (row.firstElementChild?.textContent ?? "").trim().toLowerCase().startsWith(typed));
      hit?.focus();
      return true;
    };
    document.addEventListener(
      "keydown",
      (event) => {
        if (event.key === "Alt") {
          if (!event.repeat && open < 0 && !asking() && !event.ctrlKey && !event.metaKey && !event.shiftKey) lone(true);
          return;
        }
        altLone = false;
        if (!(open < 0 ? keyClosed(event) : keyOpen(event))) return;
        event.preventDefault();
        event.stopPropagation();
      },
      true,
    );
    document.addEventListener(
      "keyup",
      (event) => {
        if (event.key !== "Alt") return;
        const alone = altLone;
        lone(false);
        if (!alone || open >= 0 || asking()) return;
        event.preventDefault();
        const from = document.activeElement;
        if (from instanceof HTMLElement && !heads.includes(from as HTMLButtonElement)) barBack = from;
        heads[0]?.focus();
      },
      true,
    );
    document.addEventListener(
      "pointerdown",
      (event) => {
        altLone = false;
        if (open >= 0 && !bar.contains(event.target as Node)) close();
      },
      true,
    );
    window.addEventListener("blur", () => {
      lone(false);
      close();
    });
    window.addEventListener("resize", () => close());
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
