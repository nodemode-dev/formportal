import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { loadJson } from "../design/markers.ts";
import { EXT_PRODUCTS, catalogueId } from "./src/engine/hosts.ts";
import { LAUNCH_DAY, dayOf, levels, type Shipped } from "./src/extensions/updatemap/days.ts";

export interface App {
  id: string;
  name: string;
  kind: string;
  summary: string;
  alt_of?: string;
  note?: string;
  group?: string;
  licence?: string;
  repository?: string;
  project_extensions?: string[];
}

interface Caps {
  kind?: string;
  lede?: string;
  project?: string;
  runs_on?: string;
  checks?: string[];
  chapters?: { id: string; kicker: string; title: string; text: string }[];
}

export interface Built {
  parts: Record<string, string[]>;
  rootState: string;
  liveRules: string;
}

const SVG: Record<string, string> = {
  home: '<path d="M4 10.5 12 4l8 6.5V19a1 1 0 0 1-1 1h-4.5v-5.5h-5V20H5a1 1 0 0 1-1-1z"/>',
  apps: '<rect x="4" y="4" width="6.5" height="6.5" rx="1.5"/><rect x="13.5" y="4" width="6.5" height="6.5" rx="1.5"/><rect x="4" y="13.5" width="6.5" height="6.5" rx="1.5"/><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.5"/>',
  updates: '<path d="M19.5 12a7.5 7.5 0 1 1-2.2-5.3M19.5 4.5v4.2h-4.2"/>',
  files: '<path d="M3.5 7A1.5 1.5 0 0 1 5 5.5h4.2l2 2H19a1.5 1.5 0 0 1 1.5 1.5v8.5A1.5 1.5 0 0 1 19 19H5a1.5 1.5 0 0 1-1.5-1.5z"/>',
  fonts: '<path d="M4 19 9.5 5h1L16 19M6.2 14h7.6"/><path d="M19.7 12.5V19"/><circle cx="17.5" cy="15.8" r="2.2"/>',
  stock: '<rect x="3.5" y="5" width="17" height="14" rx="2"/><path d="m4.5 16.5 4.5-4.5 3.5 3.5 2.5-2.5 4.5 4.5"/><circle cx="15.5" cy="9.5" r="1.4"/>',
  extensions: '<path d="M10 4.5h4v3a1.5 1.5 0 1 0 3 0v-3h2.5V9h-3a1.5 1.5 0 1 0 0 3h3v7.5H14v-3a1.5 1.5 0 1 0-3 0v3H4.5V15h3a1.5 1.5 0 1 0 0-3h-3V4.5z"/>',
  learn: '<path d="M5 5.5A1.5 1.5 0 0 1 6.5 4H19v14H6.5A1.5 1.5 0 0 0 5 19.5zM5 19.5A1.5 1.5 0 0 0 6.5 21H19"/>',
  prefs: '<path d="M10.43 5.69l.22-2.18h2.7l.22 2.18a6.5 6.5 0 0 1 1.78.74l1.7-1.39 1.91 1.91-1.39 1.7a6.5 6.5 0 0 1 .74 1.78l2.18.22v2.7l-2.18.22a6.5 6.5 0 0 1-.74 1.78l1.39 1.7-1.91 1.91-1.7-1.39a6.5 6.5 0 0 1-1.78.74l-.22 2.18h-2.7l-.22-2.18a6.5 6.5 0 0 1-1.78-.74l-1.7 1.39-1.91-1.91 1.39-1.7a6.5 6.5 0 0 1-.74-1.78l-2.18-.22v-2.7l2.18-.22a6.5 6.5 0 0 1 .74-1.78l-1.39-1.7 1.91-1.91 1.7 1.39a6.5 6.5 0 0 1 1.78-.74z"/><circle cx="12" cy="12" r="2.6"/>',
  help: '<circle cx="12" cy="12" r="8.5"/><path d="M9.7 9.5a2.4 2.4 0 1 1 3.3 2.2c-.6.3-1 .8-1 1.5v.5M12 16.8v.2"/>',
  drop: '<path d="M12 4v10M8 10l4 4 4-4M5 16v2.5A1.5 1.5 0 0 0 6.5 20h11a1.5 1.5 0 0 0 1.5-1.5V16"/>',
  arrow: '<path d="M5 12h14M13 6l6 6-6 6"/>',
  back: '<path d="M19 12H5M11 6l-6 6 6 6"/>',
  check: '<path d="m5 12.5 4.5 4.5L19 7.5"/>',
  chevron: '<path d="m14.5 6-6 6 6 6"/>',
  file: '<path d="M7 3.5h7l4 4V19a1.5 1.5 0 0 1-1.5 1.5h-9A1.5 1.5 0 0 1 6 19V5a1.5 1.5 0 0 1 1-1.5zM14 3.5V8h4"/>',
};

export const svg = (name: string, cls = "ic") =>
  `<svg class="${cls}" viewBox="0 0 24 24" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">${SVG[name] ?? ""}</svg>`;

const esc = (text: string) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

const CATEGORIES: [string, string][] = [
  ["image", "Image Editor Apps"],
  ["media", "Media Apps"],
  ["design", "Design Editor Apps"],
  ["document", "Document Editor Apps"],
  ["video", "Video Editor Apps"],
  ["audio", "Audio Editor Apps"],
  ["3d", "3D Editor Apps"],
  ["web", "Web Editor Apps"],
  ["code", "Code Editor Apps"],
  ["agentic", "Agentic Apps"],
  ["language", "Language Apps"],
  ["tools", "Tooling & Utilities Apps"],
  ["extensions", "Extensions"],
];
const CATEGORY: Record<string, string> = {
  formvis: "image", formlit: "image", formcraft: "image",
  formdam: "media", formref: "media",
  formdesign: "design", formpath: "design", formchem: "design",
  formmd: "document", formtxt: "document", formcel: "document", formpdf: "document", formdeck: "document", formledger: "document", formcite: "document",
  formcut: "video", formvfx: "video", formencoder: "video",
  formwav: "audio",
  formsculpt: "3d", formsurface: "3d", formfabric: "3d",
  formcad: "3d", formrig: "3d", formblocks: "3d", formshot: "3d",
  formmorpheus: "video", formpromo: "video", formrec: "video",
  formweb: "web",
  formpublisher: "web",
  formsubstrate: "code", formnet: "code",
  format: "agentic", formmcp: "agentic", formskills: "agentic", formslot: "agentic",
  formtools: "tools", formtray: "tools", formbench: "tools",
  formext: "extensions",
};
const CATEGORY_FALLBACK = "tools";
const MAP_WEEKS = 53;
const MONTH_NAMES = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const SPECTRUM = "spectrum";
const SPECTRUM_HUE = "#8366fe";
const ALIAS: Record<string, string> = { formportal: "formai", formskill: "formskills" };
const ICON_FILE: Record<string, string> = { formai: "formportal" };
const UPSTREAM: Record<string, string> = Object.fromEntries(Object.entries(ALIAS).map(([theirs, ours]) => [ours, theirs]));

const COMMON: Record<string, string> = {
  psd: "formvis", psb: "formvis", png: "formvis", tif: "formvis", tiff: "formvis", webp: "formvis", heic: "formvis", exr: "formvis", ora: "formvis",
  dng: "formlit", cr2: "formlit", cr3: "formlit", nef: "formlit", arw: "formlit", raf: "formlit", orf: "formlit", rw2: "formlit", jpg: "formlit", jpeg: "formlit",
  aep: "formvfx", lottie: "formvfx", mp4: "formcut", mov: "formcut", mkv: "formcut", webm: "formcut", avi: "formcut", prproj: "formcut",
  wav: "formwav", mp3: "formwav", flac: "formwav", aif: "formwav", aiff: "formwav", ogg: "formwav", m4a: "formwav",
  md: "formmd", markdown: "formmd", pptx: "formdeck", ppt: "formdeck", key: "formdeck", odp: "formdeck",
  pdf: "formpdf", svg: "formpath", ai: "formpath", eps: "formpath", indd: "formdesign", idml: "formdesign",
  xlsx: "formcel", xls: "formcel", csv: "formcel", ods: "formcel", docx: "formtxt", doc: "formtxt", odt: "formtxt", rtf: "formtxt",
  obj: "formsculpt", fbx: "formsculpt", glb: "formsculpt", gltf: "formsculpt", stl: "formsculpt", ztl: "formsculpt",
};

export function buildPortal(root: string, catalog: string, design: string): Built {
  const all = loadJson<{ products: App[] }>(resolve(catalog, "products.json")).products;
  const apps = all.filter((p) => p.id !== "formai");
  const hues = loadJson<Record<string, string>>(resolve(design, "app-hues.json"));
  const family = loadJson<{ size: number; categories?: Record<string, string> }>(resolve(root, "family.json"));
  const unannounced = family.size - apps.length - 1;
  if (!Number.isInteger(family.size) || unannounced < 0) throw new Error(`frontend/family.json says the family is ${family.size} apps, but the registry already holds ${apps.length + 1} with FormPortal; raise it with ./formportal family size <n>`);
  const unknown = Object.entries(family.categories ?? {}).filter(([, c]) => !CATEGORIES.some(([k]) => k === c));
  if (unknown.length) throw new Error(`frontend/family.json names categories that do not exist: ${unknown.map(([id, c]) => `${id}: ${c}`).join(", ")}`);
  const placedIn: Record<string, string> = { ...CATEGORY, ...(family.categories ?? {}) };
  const listed = loadJson<{ releases: { label: string; at: string | null; apps: string[]; names?: string[]; sealed?: boolean }[] }>(resolve(catalog, "schedule.json")).releases;
  const releases = listed.filter((g): g is typeof g & { at: string } => typeof g.at === "string");
  const sealed = releases.filter((g) => g.sealed);
  const schedule = releases.filter((g) => !g.sealed).map((g) => ({
    ...g,
    apps: g.apps.map((id) => ALIAS[id] ?? id).filter((id) => apps.some((p) => p.id === id)),
    extra: g.apps.filter((id) => !apps.some((p) => p.id === (ALIAS[id] ?? id)) && id !== "formportal").length + (g.names?.length ?? 0),
  }));
  const undated = listed.filter((g) => g.at === null && !g.sealed).reduce((n, g) => n + g.apps.filter((id) => id !== "formportal").length + (g.names?.length ?? 0), 0);
  const caps = (p: App): Caps => {
    const file = [p.id, UPSTREAM[p.id]].filter(Boolean).map((id) => resolve(catalog, "apps", `${id}.json`)).find((f) => existsSync(f));
    return file ? loadJson<Caps>(file) : {};
  };
  const group = (p: App) => (p.group === "adobe" ? "adobe" : "other");
  const unhued = all.filter((p) => p.id !== "formai" && !hues[p.id]).map((p) => p.id);
  if (unhued.length) throw new Error(`design/app-hues.json has no hue for ${unhued.join(", ")}`);
  const hueRules = Object.entries(hues)
    .filter(([id]) => id !== "formai")
    .map(([id, hex]) => {
      if (!/^[a-z0-9.-]+$/.test(id) || !(/^#[0-9a-fA-F]{6}$/.test(hex) || hex === SPECTRUM)) throw new Error(`design/app-hues.json: ${id} ${hex} is not an id and a #rrggbb hue or ${SPECTRUM}`);
      if (hex === SPECTRUM) return `[data-product="${id}"], [data-hue="${id}"] { --hue: color-mix(in oklab, ${SPECTRUM_HUE} calc(100% - var(--hue-depth)), #000); --hue-fill: var(--form-spectrum); }`;
      return `[data-product="${id}"], [data-hue="${id}"] { --hue: color-mix(in oklab, ${hex} calc(100% - var(--hue-depth)), #000); }`;
    });
  const has = (dir: string, id: string) => existsSync(resolve(root, "public", dir, `${id}.webp`));
  const line = (p: App) => esc(p.alt_of ? `Instead of ${p.alt_of}` : (p.note || p.summary));
  const name = (p: App, cls = "nm") => {
    const m = /^Form(.+)$/.exec(p.name);
    return m ? `<span class="${cls}"><span class="nm-f">Form</span><span class="nm-s">${esc(m[1])}</span></span>` : `<span class="${cls}"><span class="nm-f">${esc(p.name)}</span></span>`;
  };
  const icon = (pid: string, size: number, cls = "app-ic") => {
    const id = ICON_FILE[pid] ?? pid;
    return has("apps", id)
      ? `<span class="${cls}" aria-hidden="true"><img class="ic-dark" src="/apps/${esc(id)}.webp" alt="" width="${size}" height="${size}" decoding="async" /><img class="ic-light" src="/apps/${esc(id)}-light.webp" alt="" width="${size}" height="${size}" decoding="async" /></span>`
      : `<span class="${cls} app-ic-none" aria-hidden="true"></span>`;
  };
  const style = (p: App) => ` data-hue="${p.id}"`;
  const searchable = (p: App) => esc(`${p.name} ${p.summary} ${p.alt_of ?? ""} ${p.note ?? ""} ${p.kind}`.toLowerCase());
  const repo = (p: App) => (p.repository?.startsWith("https://github.com/nodemode-dev/") ? p.repository.replace(/\/$/, "") : null);
  const web = (href: string, text: string) => `<a class="link" href="${esc(href)}" data-web>${text}</a>`;
  const state = '<span class="st-text" data-field="status"></span><span class="st-ver mono" data-field="version"></span>';
  const bar = '<span class="bar" aria-hidden="true"><i></i></span>';
  const more = "<!-- @include more-menu.html -->";
  const acts = (withMore: boolean, lead = "") =>
    `<div class="acts">${lead}<button class="btn" type="button" data-act="update">Update</button><button class="btn" type="button" data-act="install">Install</button><button class="btn btn-primary" type="button" data-act="open">Open</button><span class="acts-wait">Release being prepared</span>${withMore ? more : ""}</div>`;

  const sidemine = apps.map(
    (p) =>
      `<li class="side-app" data-row="stable" data-product="${p.id}"${style(p)}><button class="nav-item nav-app" type="button" data-act="open" title="Open ${esc(p.name)}">${icon(p.id, 18, "app-ic app-ic-xs")}<span class="nav-label">${esc(p.name)}</span><span class="side-dot" aria-hidden="true"></span><span class="side-bar" aria-hidden="true"><i></i></span></button></li>`,
  );

  const dock = [
    `<li class="dk dk-self"${style(all.find((p) => p.id === "formai") ?? apps[0])}>${icon("formai", 40)}<span class="dk-tip">FormPortal</span></li>`,
    ...apps.map(
      (p) =>
        `<li class="dk" data-slot="${p.id}"${style(p)}><button class="dk-hit" type="button" data-route-to="app-${p.id}" tabindex="-1">${icon(p.id, 40)}<span class="dk-tip">${esc(p.name)}</span></button><span class="dk-seal" aria-hidden="true">?</span></li>`,
    ),
    ...Array.from({ length: unannounced }, () => '<li class="dk" data-unannounced><span class="dk-seal" aria-hidden="true">?</span></li>'),
    '<li class="dk dk-ask"><button class="dk-hit dk-ask-hit" type="button" data-soon-ask-open aria-label="Request a new Form App"><svg class="dk-ask-mark" viewBox="0 0 24 24" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"><path d="M12 7v10M7 12h10"/></svg><span class="dk-tip">Request a new Form App</span></button></li>',
  ];

  const cards = apps.map(
    (p) =>
      `<li class="ucard" data-row="stable" data-product="${p.id}"${style(p)}><button class="ucard-art" type="button" data-route-to="app-${p.id}" tabindex="-1">${icon(p.id, 64)}</button><div class="ucard-body"><button class="ucard-name" type="button" data-route-to="app-${p.id}">${name(p)}</button><p class="sub">${line(p)}</p><p class="ucard-meta"><span class="st-ver mono" data-field="version"></span><span class="st-text" data-field="status"></span></p>${bar}${acts(false)}</div></li>`,
  );

  const tiles = apps.map(
    (p) =>
      `<li class="gtile" data-row="stable" data-product="${p.id}" data-group="${group(p)}"${style(p)}><button class="gtile-art" type="button" data-route-to="app-${p.id}" tabindex="-1">${icon(p.id, 44)}</button><div class="gtile-body"><button class="gtile-name" type="button" data-route-to="app-${p.id}">${name(p)}</button><p class="sub">${line(p)}</p>${bar}${acts(false)}</div></li>`,
  );

  const sealTile = '<li class="seal soon-tile"><span class="soon-mark" aria-hidden="true">?</span><span class="soon-name">Form?</span></li>';
  const opens = (at: string) => new Date(at).toLocaleString("en-US", { month: "short", day: "numeric", hour: "numeric", minute: "2-digit", timeZoneName: "short", timeZone: "America/New_York" });
  const MORE = 40;
  const starred = all.filter((p) => repo(p)).sort((a, b) => a.name.localeCompare(b.name, "en"));
  const soon = [
    ...schedule.map(
      (g, i) =>
        `<li class="wave soon-group" data-soon-group="${i}" data-soon-at="${esc(g.at)}"><p class="wave-head"><b class="soon-date">${esc(opens(g.at))}</b><b class="soon-due">Being prepared</b><span class="wave-n" data-wave-n></span></p><ul class="wave-tiles soon-tiles">${Array.from({ length: g.apps.length + g.extra }, () => sealTile).join("")}</ul></li>`,
    ),
    ...sealed.map(
      (g) =>
        `<li class="wave-sealed" data-soon-sealed data-soon-at="${esc(g.at)}"><p class="wave-head"><b class="soon-date">${esc(opens(g.at))}</b><span class="wave-n">1 app</span></p><ul class="wave-tiles soon-tiles"><li class="seal soon-tile"><span class="soon-mark" aria-hidden="true">?</span></li></ul><div class="sealed-body"><svg class="sealed-mark" viewBox="0 0 40 40" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"><path d="M20 3.5l3.1 2.6 4-.6 1.7 3.7 3.8 1.4-.3 4 2.9 2.9-1.9 3.6 1.3 3.8-3.4 2.2-.6 4-4 .5-2.4 3.3-3.7-1.6-3.7 1.6-2.4-3.3-4-.5-.6-4-3.4-2.2 1.3-3.8-1.9-3.6 2.9-2.9-.3-4 3.8-1.4 1.7-3.7 4 .6z"/><circle cx="20" cy="20" r="9.5"/><circle cx="20" cy="17.6" r="2.4"/><path d="M18.9 19.8l-1 5.2h4.2l-1-5.2"/></svg><span class="sealed-say">Sealed until the day</span></div></li>`,
    ),
    `<template data-soon-faces>${apps.filter((p) => has("apps", ICON_FILE[p.id] ?? p.id)).map((p) => `<span class="soon-face" data-face="${p.id}"${style(p)}>${icon(p.id, 28, "app-ic soon-ic")}</span>`).join("")}</template>`,
    `<li class="wave soon-group" data-soon-extra><p class="wave-head"><b class="soon-date">Date to come</b><span class="wave-n" data-wave-n></span></p><ul class="wave-tiles soon-tiles">${Array.from({ length: MORE }, () => sealTile).join("")}</ul></li>`,
    `<li class="wave-ask" data-soon-star-tile><details class="drop drop-star"><summary class="ask-tile"><svg class="ask-mark" viewBox="0 0 24 24" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4.2l2.4 4.9 5.4.8-3.9 3.8.9 5.4L12 16.6l-4.8 2.5.9-5.4-3.9-3.8 5.4-.8z"/></svg><span class="ask-text"><b class="ask-name">Star the apps you use</b><span class="ask-sub">Pick an app to open its GitHub repository and give it a star.</span></span></summary><div class="drop-panel menu star-menu" role="group" aria-label="Star the apps you use">${starred.map((p) => `<button class="drop-item star-item" type="button" data-star="${esc(repo(p) ?? "")}"${p.id === "formai" ? "" : ` data-product="${p.id}"`}${style(p)}>${icon(p.id, 18, "app-ic app-ic-xs")}<span class="star-name">${esc(p.name)}</span></button>`).join("")}</div></details></li>`,
    `<li class="wave-ask" data-soon-review-tile><button class="ask-tile" type="button" data-soon-review="https://formai.tools/reviews/?utm_source=formportal"><svg class="ask-mark" viewBox="0 0 24 24" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M5.5 5h13A1.5 1.5 0 0 1 20 6.5v9a1.5 1.5 0 0 1-1.5 1.5H10.5L6.5 20v-3h-1A1.5 1.5 0 0 1 4 15.5v-9A1.5 1.5 0 0 1 5.5 5z"/><path d="M8 9.5h8"/><path d="M8 12.75h5"/></svg><span class="ask-text"><b class="ask-name">Leave a Review</b><span class="ask-sub">Say what you think of the Form apps on formai.tools.</span></span></button></li>`,
    `<li class="wave-ask" data-soon-ask-tile><button class="ask-tile" type="button" data-soon-ask-open><svg class="ask-mark" viewBox="0 0 24 24" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><rect x="3.5" y="3.5" width="17" height="17" rx="4.5"/><path d="M12 8v8M8 12h8"/></svg><span class="ask-text"><b class="ask-name">Request a new Form App</b><span class="ask-sub">Name an app for the Form family to take on next.</span></span></button></li>`,
  ];

  const DAY = 86_400_000;
  const launchDay = Date.UTC(2026, 10, 5);
  const launchWeek = launchDay - new Date(launchDay).getUTCDay() * DAY;
  const today = Date.now() - (Date.now() % DAY);
  const mapStart = Math.max(launchWeek, today - new Date(today).getUTCDay() * DAY - (MAP_WEEKS - 1) * 7 * DAY);
  const weekStarts = Array.from({ length: MAP_WEEKS }, (_, w) => mapStart + w * 7 * DAY);
  const monthOf = (at: number) => new Date(at).getUTCMonth();
  const monthHeads = weekStarts.map((at, w) => (w === 0 || monthOf(at) !== monthOf(weekStarts[w - 1]) ? w : -1)).filter((w) => w >= 0);
  const months = monthHeads.map((w, i) => `<span class="um-month" data-span="${(monthHeads[i + 1] ?? MAP_WEEKS) - w}">${MONTH_NAMES[monthOf(weekStarts[w])]}</span>`);
  const shipped = loadJson<{ releases: Shipped[] }>(resolve(root, "shipped.json")).releases.filter((r) => apps.some((p) => p.id === r.app) || r.app === "formai");
  const perDay = new Map<string, number>();
  for (const r of shipped) {
    const day = dayOf(r.at, "America/New_York");
    if (day && day >= LAUNCH_DAY) perDay.set(day, (perDay.get(day) ?? 0) + 1);
  }
  const level = levels(perDay);
  const builtDay = dayOf(Date.now(), "America/New_York") ?? LAUNCH_DAY;
  const days = weekStarts.flatMap((start) => Array.from({ length: 7 }, (_, d) => start + d * DAY)).map((at) => {
    const day = new Date(at).toISOString().slice(0, 10);
    const state = at < launchDay ? " data-pre" : day > builtDay ? " data-future" : level.has(day) ? ` data-level="${level.get(day)}"` : "";
    return `<span class="um-day" data-day="${day}"${state}></span>`;
  });
  const releasedCount = [...perDay.values()].reduce((a, b) => a + b, 0);
  const updatemap = [
    `<div class="um-months" aria-hidden="true">${months.join("")}</div>`,
    `<div class="um-week" aria-hidden="true"><span></span><span>Mon</span><span></span><span>Wed</span><span></span><span>Fri</span><span></span></div>`,
    `<div class="um-grid" data-um-grid tabindex="0" role="group" aria-label="App releases by day since the launch on November 5" aria-describedby="um-say">${days.join("")}</div>`,
  ];

  const changed = '<span class="st-more"><span class="mono" data-field="update-size"></span><button class="fold-head" type="button" data-notes-toggle aria-expanded="false">What changed</button></span>';
  const category = (p: App) => placedIn[p.id] ?? CATEGORY_FALLBACK;
  const placed = Object.keys(placedIn);
  const rank = (p: App) => (placed.includes(p.id) ? placed.indexOf(p.id) : placed.length);
  const pill = '<span class="row-pill" data-field="pill"><span class="pill-in"><span data-pill="lead"></span><span class="pill-ver" data-pill="ver"></span><span data-pill="tail"></span></span></span>';
  const rows = (p: App, channel: "stable" | "beta") =>
    `<li class="row app-row" data-row="${channel}" data-product="${p.id}" data-group="${category(p)}" data-search="${searchable(p)}"${style(p)}>${icon(p.id, 40)}<div class="row-id"><button class="row-name" type="button" data-route-to="app-${p.id}">${name(p)}${channel === "beta" ? ' <span class="chip">BETA</span>' : ""}</button><p class="sub" title="${line(p)}">${line(p)}</p></div><p class="row-sum" title="${esc(p.summary)}">${esc(p.summary)}</p><p class="row-state">${state}${changed}${bar}</p>${acts(true, pill)}<div class="row-notes"><div class="row-notes-in notes-text" data-field="notes"></div></div></li>`;

  const sorted = [...apps].sort((a, b) => rank(a) - rank(b));
  const filled = CATEGORIES.filter(([c]) => sorted.some((p) => category(p) === c));
  const list = filled.map(([c, title]) => `<section class="group" data-group-head="${c}"><h2 class="group-title">${esc(title)}</h2><ul class="rows">${sorted.filter((p) => category(p) === c).map((p) => rows(p, "stable")).join("")}</ul></section>`);
  const byName = [...apps].sort((a, b) => Number(a.id === "formext") - Number(b.id === "formext") || a.name.localeCompare(b.name, "en", { sensitivity: "base" }));
  const updates = byName.flatMap((p) => (["stable", "beta"] as const).map((channel) => rows(p, channel)));

  const benchPages = loadJson<{ apps: { id: string; page: string }[] }>(resolve(root, "../core/data/scores.json")).apps;
  const benchPage = (id: string) => benchPages.find((a) => (ALIAS[a.id] ?? a.id) === id)?.page ?? "https://formai.tools/benchmarks/";
  const meterBox = '<span class="bm-cell"><span class="bm-bar" aria-hidden="true"><i></i></span><span class="bm-pct" data-pct></span></span>';
  const benchCols = '<colgroup><col class="bm-c-name" /><col class="bm-c-ver" /><col class="bm-c-pct" /><col class="bm-c-rank" /><col class="bm-c-pct" /><col class="bm-c-rank" /></colgroup>';
  const benchCard = (axis: string, title: string) =>
    `<div class="bm-card" data-bench-axis="${axis}"><h4 class="bm-card-name">${title}</h4><p class="sub" data-b="${axis}-what">&nbsp;</p><p class="bm-card-pct" data-pct>&nbsp;</p><span class="bm-bar bm-bar-wide" aria-hidden="true"><i></i></span><p class="bm-card-foot"><span data-b="rank">&nbsp;</span><span class="faint" data-b="counts">&nbsp;</span></p></div>`;
  const benchmark = (p: App) =>
    `<section class="bm-app" data-bench-app="${p.id}" aria-label="${esc(p.name)} benchmark"><header class="bm-app-head"><div><h3 class="h3">Benchmark</h3><p class="sub bm-app-say" data-b="say">&nbsp;</p></div><div class="bm-app-acts"><span class="bm-test" data-bench-bench hidden><button class="btn btn-small" type="button" data-bench-test title="FormBench opens. Choose ${esc(p.name)} on its Test page.">Test it in FormBench</button></span><a class="btn btn-small" href="${esc(benchPage(p.id))}" data-web>Every check on formai.tools</a></div></header><p class="bm-due" data-b="due"></p><div class="bm-graded"><div class="bm-cards">${benchCard("parity", "Parity")}${benchCard("beyond", "Beyond")}</div><h3 class="h3">Rivals</h3><div class="bm-frame"><table class="bm-table">${benchCols}<thead><tr><th scope="col">App</th><th scope="col">Version</th><th scope="col">Parity</th><th scope="col">Rank</th><th scope="col">Beyond</th><th scope="col">Rank</th></tr></thead><tbody data-bench-rivals></tbody></table></div><h3 class="h3">Earlier versions</h3><div class="bm-frame"><table class="bm-table bm-earlier">${benchCols}<thead><tr><th scope="col">Version</th><th scope="col">Graded</th><th scope="col">Parity</th><th scope="col">Rank</th><th scope="col">Beyond</th><th scope="col">Rank</th></tr></thead><tbody data-bench-earlier></tbody></table></div><p class="fine bm-rules" data-b="grown"></p><p class="fine bm-rules" data-b="rules"></p></div><p class="fine bm-say"><span data-bench-say aria-live="polite">&nbsp;</span> <button class="link-btn bm-again" type="button" data-bench-again>Check again</button></p></section>`;
  const benchSort = (key: string, title: string, first = "none") => `<th scope="col" aria-sort="${first}"><button class="bm-sort" type="button" data-bench-sort="${key}"><span>${title}</span><svg class="ic bm-sort-ic" viewBox="0 0 24 24" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 18V6M7 11l5-5 5 5"/></svg></button></th>`;
  const benchhead = [`<tr>${benchSort("name", "App", "ascending")}${benchSort("version", "Version")}${benchSort("against", "Compared with")}${benchSort("parity", "Parity")}${benchSort("parity-rank", "Rank")}${benchSort("beyond", "Beyond")}${benchSort("beyond-rank", "Rank")}</tr>`];
  const benchrows = [...all]
    .sort((a, b) => a.name.localeCompare(b.name, "en", { sensitivity: "base" }))
    .map((p) => {
      const graded = benchPages.some((a) => (ALIAS[a.id] ?? a.id) === p.id);
      return `<tr class="bm-row" data-bench-row="${p.id}"${graded ? " data-graded" : ""}${style(p)}><th scope="row"><button class="bm-open" type="button">${icon(p.id, 26, "app-ic app-ic-s")}<span class="bm-id">${name(p.id === "formai" ? { ...p, name: "FormPortal" } : p)}<span class="bm-under" data-b="under"></span></span></button></th><td><span class="mono" data-b="version"></span><span class="bm-row-due" data-b="due"></span></td><td class="bm-against" data-b="against"></td><td data-b="parity">${meterBox}</td><td class="bm-rank" data-b="parity-rank"></td><td data-b="beyond">${meterBox}</td><td class="bm-rank" data-b="beyond-rank"></td></tr>`;
    });

  const pages = apps.map((p) => {
    const c = caps(p);
    const r = repo(p);
    const hero = has("heroes", p.id)
      ? `<div class="hero-shot"><img class="ic-dark" src="/heroes/${p.id}.webp" alt="${esc(p.name)} on screen" width="1600" height="1000" decoding="async" loading="lazy" /><img class="ic-light" src="/heroes/${p.id}-light.webp" alt="${esc(p.name)} on screen" width="1600" height="1000" decoding="async" loading="lazy" /></div>`
      : `<div class="hero-shot hero-plate" aria-hidden="true">${icon(p.id, 120)}</div>`;
    const opensList = [...new Set([...(p.project_extensions ?? []), ...(c.project ? [c.project] : []), ...Object.entries(COMMON).filter(([, id]) => id === p.id).map(([ext]) => `.${ext}`)])].slice(0, 12);
    const does = (c.checks ?? []).slice(0, 6).map((t) => `<li>${esc(t)}</li>`).join("");
    const linked = (text: string) => text.split(/(https:\/\/github\.com\/nodemode-dev\/[^\s<>"]+)/).map((part, i) => (i % 2 ? web(part, esc(part.replace(/^https:\/\/github\.com\//, "").replace("/blob/main/", "/"))) : esc(part))).join("");
    const chapters = (c.chapters ?? []).map((ch) => `<li class="chapter"><p class="chapter-kicker">${esc(ch.kicker)}</p><h4 class="chapter-title">${esc(ch.title)}</h4><p class="chapter-text">${linked(ch.text)}</p></li>`).join("");
    const sizeNote = "This is the size of the download, not the space the app takes once installed.";
    const links = r ? `${web(`${r}#readme`, "Guide and docs")}${web("https://formai.tools/download/", "Every release")}${web(`${r}/issues/new`, "Report a problem")}${web(`${r}/discussions`, "Ask the community")}` : "";
    const beta = `<div class="beta-row" data-row="beta" data-product="${p.id}"${style(p)}><div><h3 class="h3">Beta</h3><p class="sub">The next version while it is still being tested. It installs beside ${esc(p.name)}, keeps its own settings, and can be unstable.</p><p class="row-state">${state}${bar}</p></div>${acts(true)}${r ? `<p class="links">${web(`${r}/issues/new?labels=beta&title=${encodeURIComponent(`${p.name} beta: `)}`, "Send feedback on the beta")}</p>` : ""}</div>`;
    const agents = `<section class="ap-agents" data-agents="${p.id}" hidden aria-label="${esc(p.name)} with your AI tools"><h3 class="h3">Use ${esc(p.name)} with your AI tools</h3><p class="sub">${esc(p.name)} has its own MCP server. FormPortal adds it to Claude Code, Codex, Cursor, Antigravity and Grok and starts whichever version is installed.</p><ul class="agent-list">${[["claude", "Claude Code"], ["codex", "Codex"], ["cursor", "Cursor"], ["antigravity", "Antigravity"], ["grok", "Grok"]].map(([id, label]) => `<li class="agent" data-client="${id}"><span class="agent-name">${label}</span><span class="agent-state" data-agent-state>Checking</span></li>`).join("")}</ul><div class="agent-acts"><button class="btn btn-primary" type="button" data-agents-connect>Connect</button><button class="btn" type="button" data-agents-disconnect>Disconnect</button><button class="btn" type="button" data-agents-check>Check the MCP server</button></div><div class="agent-check" role="status"><p class="sub" data-check-says>Starts the app's own server and asks it for its tools.</p><p class="fine mono" data-check-last></p></div></section>`;
    return `<section class="pane pane-app" data-pane="app-${p.id}" data-title="${esc(p.name)}" data-product="${p.id}" data-tab="overview" aria-label="${esc(p.name)}"${style(p)}>
<header class="hero" data-row="stable" data-product="${p.id}"><div class="hero-in"><button class="back" type="button" data-route-to="apps">${svg("back")}<span>Apps</span></button>
<div class="hero-id">${icon(p.id, 88, "app-ic app-ic-hero")}<div class="hero-text"><h1 class="hero-name">${name(p, "nm nm-big")}</h1><p class="hero-alt">${line(p) || esc(c.kind ?? "")}</p><p class="chips"><span class="mono" data-field="version"></span><span class="mono chip-size" title="${sizeNote}">Download size <span data-field="size"></span></span><span>${esc((p.licence ?? "").toUpperCase())}</span><span>MACOS · WINDOWS · LINUX</span></p></div></div>
<div class="hero-acts"><p class="row-state">${state}${bar}</p>${acts(true)}</div>${hero}</div></header>
<div class="page page-app"><nav class="tabs" role="tablist" aria-label="${esc(p.name)}"><button type="button" role="tab" data-tab-to="overview">Overview</button><button type="button" role="tab" data-tab-to="new">What's new</button><button type="button" role="tab" data-tab-to="versions">Versions and beta</button><button type="button" role="tab" data-tab-to="benchmark">Benchmark</button><button type="button" role="tab" data-tab-to="ai">AI tools</button></nav>
<div class="tab" data-tab-pane="overview"><div class="ov"><div class="ov-main"><p class="lede">${esc(c.lede ?? p.summary)}</p>${does ? `<h3 class="h3">What it does</h3><ul class="does">${does}</ul>` : ""}${chapters ? `<h3 class="h3">How it works</h3><ul class="chapters">${chapters}</ul>` : ""}</div>
<aside class="facts" data-row="stable" data-product="${p.id}"><dl><div><dt>Released</dt><dd data-field="date"></dd></div>${opensList.length ? `<div><dt>Opens</dt><dd class="chips">${opensList.map((e) => `<span>${esc(e.toUpperCase())}</span>`).join("")}</dd></div>` : ""}<div><dt>Runs on</dt><dd>${esc(c.runs_on ?? "macOS, Windows and Linux")}</dd></div><div><dt>Licence</dt><dd>${esc(p.licence ?? "")} · free</dd></div><div><dt>Benchmark</dt><dd><button class="link-btn bm-fact" type="button" data-bench-tab><span data-bench-fact>Not graded yet</span> ${svg("arrow")}</button></dd></div><div><dt>Agent skills</dt><dd class="facts-skills" data-skills><button class="link-btn skills-yes" type="button" data-route-to="app-formskills">Read them in FormSkills ${svg("arrow")}</button><span class="skills-no">None published yet</span></dd></div><div><dt>Download</dt><dd class="mono" data-field="file"></dd></div><div class="facts-size"><dt>Download size</dt><dd><span class="mono" data-field="size"></span><span class="fine facts-size-note">${sizeNote}</span></dd></div><div><dt>SHA-256</dt><dd class="mono facts-hash" data-field="sha256"></dd></div><div class="facts-held"><dt>Newer on GitHub</dt><dd data-field="held"></dd></div><div><dt>Installed in</dt><dd class="mono facts-hash facts-path" data-field="path"></dd></div><div><dt>Installed SHA-256</dt><dd class="mono facts-hash facts-own" data-field="installed-sha256"></dd></div></dl></aside></div><p class="links">${links}</p></div>
<div class="tab" data-tab-pane="new"><div class="notes" data-row="stable" data-product="${p.id}"><p class="sub"><span data-field="version" class="mono"></span> · <span data-field="date"></span></p><div class="notes-text" data-field="notes"></div></div></div>
<div class="tab" data-tab-pane="versions"><section class="vers" data-row="stable" data-product="${p.id}" aria-label="Versions of ${esc(p.name)}"><h3 class="h3">Versions</h3><p class="fine vers-size-note">Each size is the download size, not the space the app takes once installed.</p><p class="vers-kept"><span>Kept to go back to: <b class="mono" data-field="previous"></b></span><button class="btn btn-small" type="button" data-act="rollback">Go back to the version before</button></p><ul class="ver-list" data-ver-list aria-label="Versions of ${esc(p.name)}"></ul>${r ? `<p class="links vers-older">${web(`${r}/releases`, "Older versions on GitHub")}</p>` : ""}</section><section class="place-box" data-app-place="${p.id}" aria-label="Where ${esc(p.name)} goes"><h3 class="h3">Where it goes</h3><p class="place-path mono" data-place-path>&nbsp;</p><p class="cv-prefs-line links"><button class="link-btn" type="button" data-place-browse>Change folder...</button> <button class="link-btn" type="button" data-place-default hidden>Use the apps folder</button></p><div class="place-paste"><input class="field" type="text" spellcheck="false" autocomplete="off" data-place-input aria-label="Folder path" placeholder="Paste a folder path" /><button class="btn btn-small" type="button" data-place-use>Use</button></div><p class="fine" data-place-status>Every version of ${esc(p.name)}, and the one kept to go back to, goes here. Changing it moves them; close ${esc(p.name)} first.</p></section>${beta}</div>
<div class="tab" data-tab-pane="benchmark">${benchmark(p)}</div>
<div class="tab" data-tab-pane="ai">${agents}<p class="sub ai-none">${esc(p.name)} has no MCP server of its own yet. <button class="link-btn" type="button" data-route-to="app-formmcp">FormMCP</button> connects your AI tools to every Form app at once.</p></div>
</div></section>`;
  });

  const autolist = apps.map(
    (p) => `<li class="auto-item" data-row="stable" data-product="${p.id}">${`<label class="check">${icon(p.id, 22, "app-ic app-ic-s")}<span class="auto-name">${esc(p.name)}</span><input type="checkbox" class="switch" data-auto /></label>`}</li>`,
  );

  const ownagents = loadJson<{ clients: { id: string; label: string }[] }>(resolve(root, "../core/data/agent-clients.json")).clients.map(
    (c) => `<li class="own-item" data-own-client="${esc(c.id)}"><span class="own-name">${esc(c.label)}</span><span class="own-state" data-own-state aria-live="polite">&nbsp;</span><button class="btn btn-small own-act" type="button" data-own-act disabled>Connect</button><p class="fine own-note" data-own-note>&nbsp;</p></li>`,
  );

  const learn = apps.filter((p) => repo(p)).map((p) => `<li class="learn" data-product="${p.id}"${style(p)}>${icon(p.id, 40)}<div class="learn-text"><h3 class="learn-name">${name(p)}</h3><p class="links">${web(`${repo(p)}#readme`, "Guide and docs")}${web("https://formai.tools/download/", "Every release")}${web(`${repo(p)}/discussions`, "Ask the community")}</p></div></li>`);

  const extIds = EXT_PRODUCTS.map(catalogueId).filter((id) => all.some((p) => p.id === id));
  const extfilters = extIds.map((id) => `<button class="seg-item" type="button" data-ext-filter="${id}" data-product="${id}" aria-pressed="false">${esc(all.find((p) => p.id === id)?.name ?? id)}</button>`);

  const fileApps: Record<string, string> = { ...COMMON };
  for (const p of apps) {
    for (const ext of [...(p.project_extensions ?? []), ...(caps(p).project ? [caps(p).project as string] : [])]) fileApps[ext.replace(/^\./, "").toLowerCase()] = p.id;
  }

  const parts: Record<string, string[]> = {
    sidemine,
    dock,
    cards,
    tiles,
    soon,
    updatemap,
    umsay: [releasedCount === 1 ? "1 release since the launch on November 5" : `${releasedCount} releases since the launch on November 5`],
    all: list,
    updates,
    pages,
    benchhead,
    benchrows,
    autolist,
    ownagents,
    learn,
    extfilters,
    total: [String(apps.length)],
    fileapps: [esc(JSON.stringify(fileApps))],
  };
  const left = schedule.map((g) => g.apps.length + g.extra);
  const rootState = ` data-live=""${left.map((n, i) => ` data-soon-g${i}="${n}"`).join("")} data-soon-left="${left.reduce((a, b) => a + b, 0)}" data-soon-more="${Math.min(MORE, undated)}"`;

  const liveRules = [
    ...hueRules,
    `.um-months, .um-grid { grid-template-columns: repeat(${MAP_WEEKS}, minmax(0, 1fr)); }`,
    ...[...new Set(monthHeads.map((w, i) => (monthHeads[i + 1] ?? MAP_WEEKS) - w))].map((n) => `.um-month[data-span="${n}"] { grid-column-end: span ${n}; }`),
    ...apps.map((p) => `html:not([data-live~="${p.id}"]) [data-product="${p.id}"]:not([data-path]) { display: none !important; }`),
    ...apps.map((p) => `html[data-live~="${p.id}"] .dk[data-slot="${p.id}"] { order: 0; } html[data-live~="${p.id}"] .dk[data-slot="${p.id}"] .dk-hit { display: grid; } html[data-live~="${p.id}"] .dk[data-slot="${p.id}"] .dk-seal { display: none; }`),
    ...apps.map((p) => `html:not([data-live~="${p.id}"], [data-live=""]) .bm-row[data-bench-row="${p.id}"] { display: none; }`),
    ...schedule.flatMap((g, i) => [
      `html[data-soon-g${i}="0"] [data-soon-group="${i}"] { display: none; }`,
      ...Array.from({ length: g.apps.length + g.extra }, (_, k) => `html[data-soon-g${i}="${k}"] [data-soon-group="${i}"] .soon-tile:nth-child(n + ${k + 1}) { display: none; }`),
    ]),
    `html[data-soon-more="0"] [data-soon-extra] { display: none; }`,
    ...Array.from({ length: MORE - 1 }, (_, k) => `html[data-soon-more="${k + 1}"] [data-soon-extra] .soon-tile:nth-child(n + ${k + 2}) { display: none; }`),
    `html[data-soon-unsealed] [data-soon-sealed], html[data-soon-ask] [data-soon-sealed], html[data-soon-ask] [data-soon-group] { display: none; }`,
    ...extIds.map((id) => `[data-pane="extensions"][data-filter="${id}"] .ext:not([data-product="${id}"]) { display: none; }`),
    ...CATEGORIES.map(([c]) => {
      const none = apps.filter((p) => category(p) === c).map((p) => `:not([data-live~="${p.id}"])`).join("");
      return `html${none} [data-group-head="${c}"] { display: none; }`;
    }),
  ].join("\n");

  return { parts, rootState, liveRules };
}
