import { t } from "../../i18n/index.ts";
import type { Extension } from "../registry.ts";
import { lookMode, lookOf, LOOKS } from "./looks.ts";

const KEY = "formportal-theme";
const SHARED = "nodemode_ui_settings";
const OWN_ACCENT = "formportal-accent";
const APPEARANCE = 3;
const ACCENT = "#f97316";
const HEX = /^#[0-9a-fA-F]{6}$/;

export function accentInk(hex: string): "#000000" | "#ffffff" {
  const h = hex.replace("#", "");
  const full = h.length === 3 ? h.split("").map((c) => c + c).join("") : h.slice(0, 6);
  const n = parseInt(full, 16);
  if (Number.isNaN(n)) return "#ffffff";
  const lin = (c: number): number => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  };
  const lum = 0.2126 * lin((n >> 16) & 255) + 0.7152 * lin((n >> 8) & 255) + 0.0722 * lin(n & 255);
  return (lum + 0.05) / 0.05 >= 1.05 / (lum + 0.05) ? "#000000" : "#ffffff";
}

export function savedAccent(): string | "spectrum" {
  try {
    const own = localStorage.getItem(OWN_ACCENT);
    if (own === "spectrum") return "spectrum";
    const saved = JSON.parse(localStorage.getItem(SHARED) || "null");
    if (saved && typeof saved.accentColor === "string" && HEX.test(saved.accentColor)) return saved.accentColor.toLowerCase();
  } catch {
    return "spectrum";
  }
  return "spectrum";
}

const modeOf = (value: unknown): string => (value === "light" || value === "system" || value === "amoled" ? value : lookOf(value) ? String(value) : "dark");

function swatches(grid: HTMLElement, named: HTMLElement | null): void {
  for (const look of LOOKS) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "look";
    b.dataset.look = look.id;
    b.dataset.themeSet = lookMode(look);
    b.title = look.label;
    b.setAttribute("aria-label", look.label);
    b.setAttribute("aria-pressed", "false");
    grid.append(b);
  }
  if (!named) return;
  const name = (from: EventTarget | null) => {
    const at = (from instanceof Element ? from.closest<HTMLElement>(".look") : null) ?? grid.querySelector<HTMLElement>('.look[aria-pressed="true"]');
    const text = at?.title ?? "";
    if (named.textContent !== text) named.textContent = text;
  };
  grid.addEventListener("pointerover", (event) => name(event.target));
  grid.addEventListener("focusin", (event) => name(event.target));
  grid.addEventListener("pointerleave", () => name(null));
  grid.addEventListener("focusout", () => name(null));
}

export const theme: Extension = {
  id: "theme",
  setup(engine) {
    const root = document.documentElement;
    const grid = document.querySelector<HTMLElement>("[data-looks]");
    const named = document.querySelector<HTMLElement>("[data-look-name]");
    if (grid) swatches(grid, named);
    const buttons = Array.from(document.querySelectorAll<HTMLButtonElement>("[data-theme-set]"));

    const media = window.matchMedia("(prefers-color-scheme: light)");
    const read = (): string => {
      try {
        return modeOf(localStorage.getItem(KEY));
      } catch {
        return "dark";
      }
    };
    let mode = read();
    const effective = () => (mode === "system" ? media.matches : mode === "light" || lookOf(mode)?.light === true);

    const paint = (light: boolean) => {
      const look = lookOf(mode);
      if (!look) {
        if (root.hasAttribute("data-look")) root.removeAttribute("data-look");
      } else if (root.getAttribute("data-look") !== look.id) root.setAttribute("data-look", look.id);
      if (light) {
        if (root.getAttribute("data-theme") !== "light") root.setAttribute("data-theme", "light");
      } else if (root.hasAttribute("data-theme")) root.removeAttribute("data-theme");
      const oled = !light && (mode === "amoled" || look?.black === true);
      if (root.hasAttribute("data-oled") !== oled) root.toggleAttribute("data-oled", oled);
      for (const b of buttons) {
        const on = String(b.dataset.themeSet === mode);
        if (b.getAttribute("aria-pressed") !== on) b.setAttribute("aria-pressed", on);
      }
      if (named && named.textContent !== (look?.label ?? "")) named.textContent = look?.label ?? "";
    };

    engine.command("theme.set", (arg) => {
      mode = modeOf(arg);
      try {
        localStorage.setItem(KEY, mode);
      } catch {
        root.toggleAttribute("data-theme-unsaved", true);
      }
      if (engine.state.light === effective()) paint(effective());
      else engine.setTheme(effective());
    });
    engine.on("theme", ({ light }) => paint(light));
    media.addEventListener("change", () => {
      if (mode === "system") engine.setTheme(media.matches);
    });
    for (const b of buttons) b.addEventListener("click", () => engine.dispatch("theme.set", b.dataset.themeSet));
    paint(engine.state.light);

    const picker = document.querySelector<HTMLInputElement>("[data-accent]");
    const spectrum = document.querySelector<HTMLButtonElement>("[data-accent-spectrum]");
    const VARS = ["--accent-color", "--accent-color-dim", "--accent-color-hover", "--text-on-accent"];
    const apply = (accent: string) => {
      const on = accent === "spectrum";
      if (on) {
        for (const name of VARS) if (root.style.getPropertyValue(name)) root.style.removeProperty(name);
        if (root.getAttribute("data-accent") !== "spectrum") root.setAttribute("data-accent", "spectrum");
      } else {
        if (root.hasAttribute("data-accent")) root.removeAttribute("data-accent");
        root.style.setProperty("--accent-color", accent);
        root.style.setProperty("--accent-color-dim", `${accent}33`);
        root.style.setProperty("--accent-color-hover", `color-mix(in srgb, ${accent} 82%, #ffffff)`);
        root.style.setProperty("--text-on-accent", accentInk(accent));
      }
      if (spectrum && spectrum.getAttribute("aria-pressed") !== String(on)) spectrum.setAttribute("aria-pressed", String(on));
      if (picker && picker.hasAttribute("data-off") !== on) picker.toggleAttribute("data-off", on);
    };
    const keep = (accent: string) => {
      try {
        if (accent === "spectrum") {
          localStorage.setItem(OWN_ACCENT, "spectrum");
          return;
        }
        localStorage.setItem(OWN_ACCENT, "solid");
        const raw = localStorage.getItem(SHARED);
        const merged = { ...(raw ? JSON.parse(raw) : {}), accentColor: accent, appearance: APPEARANCE };
        localStorage.setItem(SHARED, JSON.stringify(merged));
      } catch {
        engine.setNotice(t("This choice could not be saved on this computer."));
      }
    };
    const current = savedAccent();
    if (picker) {
      const shown = current === "spectrum" ? ACCENT : current;
      if (picker.value !== shown) picker.value = shown;
      picker.addEventListener("input", () => apply(picker.value));
      picker.addEventListener("change", () => keep(picker.value));
    }
    spectrum?.addEventListener("click", () => {
      apply("spectrum");
      keep("spectrum");
    });
    apply(current);
  },
};
