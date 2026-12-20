import schedule from "../../../../catalog/schedule.json";
import bundled from "../../../shipped.json";
import type { Engine } from "../../engine/index.ts";
import { language, t } from "../../i18n/index.ts";
import { liveNow } from "../live/index.ts";
import type { Extension } from "../registry.ts";
import { LAUNCH_DAY, dayOf, levels, type Shipped } from "./days.ts";

const KEY = "formportal.shipped";
const KEEP = 4000;
const SHOWN = 12;
const ALIAS: Record<string, string> = { formportal: "formai", formskill: "formskills" };
const SHIPPED: Shipped[] = (bundled as { releases: Shipped[] }).releases;
const BUNDLED_APPS = new Set(SHIPPED.map((r) => r.app));
const BUNDLED_KEYS = new Set(SHIPPED.map((r) => `${r.app}@${r.version}`));
const LAUNCHED = Date.parse(`${LAUNCH_DAY}T05:00:00Z`);
const RELEASE_DAY = new Map<string, number>();
for (const group of schedule.releases as { at: string | null; apps: string[]; sealed?: boolean }[]) {
  if (!group.at || group.sealed) continue;
  for (const id of group.apps) if (!RELEASE_DAY.has(ALIAS[id] ?? id)) RELEASE_DAY.set(ALIAS[id] ?? id, Date.parse(group.at));
}
const TIP_DAY: Intl.DateTimeFormatOptions = { weekday: "short", month: "short", day: "numeric" };

interface Entry {
  app: string;
  version: string;
  at: number;
}

interface Item extends Entry {
  released: boolean;
}

function remembered(): Record<string, number> {
  try {
    const kept = JSON.parse(localStorage.getItem(KEY) ?? "{}") as unknown;
    return kept && typeof kept === "object" ? (kept as Record<string, number>) : {};
  } catch {
    return {};
  }
}

function remember(seen: Record<string, number>): void {
  try {
    const rows = Object.entries(seen).sort((a, b) => b[1] - a[1]).slice(0, KEEP);
    localStorage.setItem(KEY, JSON.stringify(Object.fromEntries(rows)));
  } catch {}
}

export function knownReleases(app: string): { version: string; at: number; page: boolean | null }[] {
  const found = new Map<string, { at: number; page: boolean | null }>();
  for (const r of SHIPPED) if (r.app === app) found.set(r.version, { at: Date.parse(r.at), page: typeof r.page === "boolean" ? r.page : null });
  for (const [key, at] of Object.entries(remembered())) {
    const cut = key.lastIndexOf("@");
    if (cut > 0 && key.slice(0, cut) === app && typeof at === "number" && !found.has(key.slice(cut + 1))) found.set(key.slice(cut + 1), { at, page: null });
  }
  return [...found].map(([version, r]) => ({ version, ...r }));
}

function entries(engine: Engine): Entry[] {
  const found = new Map<string, Entry>();
  const add = (app: string, version: string, at: number) => {
    const key = `${app}@${version}`;
    if (!Number.isFinite(at) || found.has(key)) return;
    found.set(key, { app, version, at });
  };
  for (const r of SHIPPED) add(r.app, r.version, Date.parse(r.at));
  const seen = remembered();
  let grew = false;
  for (const p of engine.state.catalog?.products ?? []) {
    for (const channel of ["stable", "beta"] as const) {
      const latest = p.channels[channel];
      if (!latest) continue;
      for (const r of [latest, ...(latest.history ?? [])]) {
        const at = Date.parse(r.published);
        const key = `${p.id}@${r.version}`;
        if (Number.isFinite(at) && at >= LAUNCHED && !BUNDLED_KEYS.has(key) && seen[key] === undefined) {
          seen[key] = at;
          grew = true;
        }
      }
    }
  }
  if (grew) remember(seen);
  for (const [key, at] of Object.entries(seen)) {
    const cut = key.lastIndexOf("@");
    if (cut > 0 && typeof at === "number") add(key.slice(0, cut), key.slice(cut + 1), at);
  }
  return [...found.values()].filter((e) => e.at >= LAUNCHED && (liveNow(e.app) || e.app === "formai" || BUNDLED_APPS.has(e.app)));
}

function byDay(list: Entry[]): Map<string, Item[]> {
  const first = new Map<string, number>();
  for (const e of list) if (!first.has(e.app) || e.at < (first.get(e.app) ?? Infinity)) first.set(e.app, e.at);
  const days = new Map<string, Item[]>();
  for (const e of list) {
    const day = dayOf(e.at);
    if (!day || day < LAUNCH_DAY) continue;
    const opened = RELEASE_DAY.get(e.app);
    const released = opened !== undefined && opened >= LAUNCHED && first.get(e.app) === e.at;
    const items = days.get(day) ?? [];
    items.push({ ...e, released });
    days.set(day, items);
  }
  return days;
}

export const updatemap: Extension = {
  id: "updatemap",
  setup(engine) {
    const grid = document.querySelector<HTMLElement>("[data-um-grid]");
    const say = document.querySelector<HTMLElement>("[data-um-say]");
    const tip = document.querySelector<HTMLElement>("[data-um-tip]");
    const tipDay = tip?.querySelector<HTMLElement>("[data-um-tip-day]");
    const tipList = tip?.querySelector<HTMLElement>("[data-um-tip-list]");
    if (!grid || !tip || !tipDay || !tipList) return;
    const cells = Array.from(grid.querySelectorAll<HTMLElement>(".um-day"));
    let days = new Map<string, Item[]>();
    let active = -1;

    const write = (cell: HTMLElement, name: string, value: string | null) => {
      if (value === null) {
        if (cell.hasAttribute(name)) cell.removeAttribute(name);
      } else if (cell.getAttribute(name) !== value) cell.setAttribute(name, value);
    };

    const paint = () => {
      days = byDay(entries(engine));
      const counts = new Map([...days].map(([day, items]) => [day, items.length]));
      const level = levels(counts);
      const today = dayOf(Date.now()) ?? LAUNCH_DAY;
      for (const cell of cells) {
        const day = cell.dataset.day ?? "";
        if (cell.hasAttribute("data-pre")) continue;
        write(cell, "data-future", day > today ? "" : null);
        write(cell, "data-level", day <= today && level.has(day) ? String(level.get(day)) : null);
      }
      const total = [...counts.values()].reduce((a, b) => a + b, 0);
      const text = total === 1 ? t("1 release since the launch on November 5") : t("{n} releases since the launch on November 5", { n: total });
      if (say && say.textContent !== text) say.textContent = text;
      if (active >= 0) show(active);
    };

    const usable = (i: number) => {
      const cell = cells[i];
      return Boolean(cell) && !cell.hasAttribute("data-pre") && !cell.hasAttribute("data-future");
    };

    const show = (i: number) => {
      const cell = cells[i];
      if (!cell || !usable(i)) return hide();
      active = i;
      const day = cell.dataset.day ?? "";
      const items = [...(days.get(day) ?? [])].sort((a, b) => engine.name(a.app).localeCompare(engine.name(b.app), language(), { sensitivity: "base" }));
      const when = new Date(`${day}T12:00:00`).toLocaleDateString(language(), TIP_DAY);
      const count = items.length === 0 ? t("No releases") : items.length === 1 ? t("1 release") : t("{n} releases", { n: items.length });
      tipDay.textContent = `${when} · ${count}`;
      const more = items.length - SHOWN;
      const tail = document.createElement("li");
      tail.className = "um-tip-more";
      tail.textContent = t("and {n} more", { n: more });
      tipList.replaceChildren(
        ...items.slice(0, SHOWN).map((item) => {
          const row = document.createElement("li");
          row.className = "um-tip-row";
          const dot = document.createElement("span");
          dot.className = "um-tip-dot";
          dot.dataset.hue = item.app;
          const name = document.createElement("b");
          name.className = "um-tip-name";
          name.textContent = engine.name(item.app);
          const what = document.createElement("span");
          what.className = "um-tip-what";
          what.textContent = item.released ? t("Released {v}", { v: item.version }) : t("Updated to {v}", { v: item.version });
          row.append(dot, name, what);
          return row;
        }),
        ...(more > 0 ? [tail] : []),
      );
      for (const c of cells) if (c !== cell && c.hasAttribute("data-active")) c.removeAttribute("data-active");
      if (!cell.hasAttribute("data-active")) cell.setAttribute("data-active", "");
      if (!tip.matches(":popover-open")) tip.showPopover();
      const box = cell.getBoundingClientRect();
      const own = tip.getBoundingClientRect();
      const left = Math.min(Math.max(8, box.left + box.width / 2 - own.width / 2), window.innerWidth - own.width - 8);
      const below = box.bottom + 8;
      const top = below + own.height + 8 <= window.innerHeight ? below : Math.max(8, box.top - own.height - 8);
      tip.style.setProperty("left", `${Math.round(left)}px`);
      tip.style.setProperty("top", `${Math.round(top)}px`);
    };

    const hide = () => {
      active = -1;
      for (const c of cells) if (c.hasAttribute("data-active")) c.removeAttribute("data-active");
      if (tip.matches(":popover-open")) tip.hidePopover();
    };

    grid.addEventListener("pointerover", (event) => {
      const cell = event.target instanceof Element ? event.target.closest<HTMLElement>(".um-day") : null;
      const i = cell ? cells.indexOf(cell) : -1;
      if (i >= 0 && usable(i)) show(i);
      else if (document.activeElement !== grid) hide();
    });
    grid.addEventListener("pointerleave", () => {
      if (document.activeElement !== grid) hide();
    });
    grid.addEventListener("focus", () => {
      const today = dayOf(Date.now()) ?? LAUNCH_DAY;
      const at = cells.findIndex((c) => c.dataset.day === today);
      show(at >= 0 ? at : cells.findIndex((_, i) => usable(i)));
    });
    grid.addEventListener("blur", hide);
    grid.addEventListener("keydown", (event) => {
      if (event.key === "Escape") return hide();
      const step = { ArrowUp: -1, ArrowDown: 1, ArrowLeft: -7, ArrowRight: 7 }[event.key];
      if (step === undefined) return;
      event.preventDefault();
      const next = (active < 0 ? 0 : active) + step;
      if (usable(next)) show(next);
    });
    window.addEventListener("scroll", hide, { capture: true, passive: true });

    engine.on("source", paint);
    engine.on("install", paint);
  },
};
