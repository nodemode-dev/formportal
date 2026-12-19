import { pickBridge } from "../../bridge/index.ts";
import type { Engine } from "../../engine/index.ts";
import type { UpcomingDay, UpcomingView } from "../../engine/types.ts";
import { language, t } from "../../i18n/index.ts";

const KEY = "formportal.soon";
const HOUR = 3600 * 1000;
const OPENS: Intl.DateTimeFormatOptions = { month: "short", day: "numeric", hour: "numeric", minute: "2-digit", timeZoneName: "short" };
export const opening = (at: string | number): string => new Date(at).toLocaleString(language(), OPENS);
export const REQUEST = "https://github.com/orgs/nodemode-dev/discussions/new?category=replicate-app-request";

export function requestAddress(name: string, use: string, link: string): string {
  const said = use.trim().replace(/\r?\n/g, "\r\n");
  const body = link ? (said ? `${said}\r\n\r\nLink: ${link}` : `Link: ${link}`) : said;
  return `${REQUEST}&title=${encodeURIComponent(`Replicate: ${name.trim()}`)}&body=${encodeURIComponent(body)}`;
}

const linkOk = (text: string): boolean => {
  if (text === "") return true;
  if (!text.startsWith("https://") || text.length > 300 || /\s/.test(text)) return false;
  try {
    return new URL(text).hostname.includes(".");
  } catch {
    return false;
  }
};

let asking: Promise<boolean> | null = null;
export const askSite = (): Promise<boolean> =>
  (asking ??= pickBridge()
    .preferences()
    .then((p) => p.ask_site === true)
    .catch(() => false));
let first: Promise<UpcomingView> | null = null;
let askedRun = false;
export const upcomingOnce = (): Promise<UpcomingView> =>
  (first ??= askSite().then((ask) => {
    if (ask) askedRun = true;
    return pickBridge().siteUpcoming(ask);
  }));

export function onTheWay(engine: Engine, bundled: number[]): void {
  const bridge = pickBridge();
  const root = document.documentElement;
  const list = document.querySelector<HTMLElement>("[data-soon] .waves");
  const askTile = list?.querySelector<HTMLElement>(":scope > .wave-ask") ?? null;
  const sealedAt = Array.from(document.querySelectorAll<HTMLElement>("[data-soon-sealed]")).map((el) => Date.parse(el.dataset.soonAt ?? ""));
  const shown = new Map<string, HTMLElement>();

  const flag = (name: string, on: boolean) => {
    if (root.hasAttribute(name) !== on) root.toggleAttribute(name, on);
  };
  const put = (node: Element | null, text: string) => {
    if (node && node.textContent !== text) node.textContent = text;
  };
  const heading = document.querySelector<HTMLElement>("#h-soon");
  const name = (title: string) => {
    if (heading?.dataset.state === title) return;
    const text = title === "request" ? t("Request") : title === "horizon" ? t("New app on the horizon") : t("Buffering...");
    const node = heading?.firstChild;
    if (node instanceof Text) {
      if (node.nodeValue !== text) node.nodeValue = text;
    } else put(heading, text);
    if (heading) heading.dataset.state = title;
  };
  const apps = (n: number) => (n === 1 ? t("1 app") : t("{n} apps", { n }));
  const day = (at: string) => opening(at);

  const tile = (d: UpcomingDay): HTMLElement => {
    const li = document.createElement("li");
    const head = document.createElement("p");
    const date = document.createElement("b");
    head.className = "wave-head";
    date.className = "soon-date";
    head.append(date);
    li.append(head);
    if (d.sealed) {
      const seal = document.querySelector("[data-soon-sealed] .sealed-body");
      li.className = "wave-sealed";
      if (seal) li.append(seal.cloneNode(true));
    } else {
      const n = document.createElement("span");
      const tiles = document.createElement("ul");
      li.className = "wave-site";
      li.dataset.soonAt = d.at;
      n.className = "wave-n";
      tiles.className = "wave-tiles soon-tiles";
      head.append(n);
      li.append(tiles);
    }
    return li;
  };

  const paintDay = (li: HTMLElement, d: UpcomingDay) => {
    put(li.querySelector(".soon-date"), day(d.at));
    if (d.sealed) return;
    put(li.querySelector(".wave-n"), apps(d.count));
    const tiles = li.querySelector(".wave-tiles");
    if (!tiles) return;
    const want = Math.min(d.count, 40);
    while (tiles.children.length > want) tiles.lastElementChild?.remove();
    while (tiles.children.length < want) {
      const seal = document.createElement("li");
      const mark = document.createElement("span");
      seal.className = "seal soon-tile";
      mark.className = "soon-mark";
      mark.setAttribute("aria-hidden", "true");
      mark.textContent = "?";
      const name = document.createElement("span");
      name.className = "soon-name";
      name.textContent = "Form?";
      seal.append(mark, name);
      tiles.append(seal);
    }
  };

  const siteDays = (view: UpcomingView) => {
    const now = Date.now();
    const extra = view.dated.filter((d) => {
      const at = Date.parse(d.at);
      if (!(at > now)) return false;
      return d.sealed ? !sealedAt.includes(at) : d.count > 0 && !bundled.includes(at);
    });
    const keys = new Set(extra.map((d) => `${d.sealed ? "s" : "d"}${d.at}`));
    for (const [key, li] of shown) {
      if (!keys.has(key)) {
        li.remove();
        shown.delete(key);
      }
    }
    for (const d of extra) {
      const key = `${d.sealed ? "s" : "d"}${d.at}`;
      let li = shown.get(key);
      if (!li) {
        li = tile(d);
        shown.set(key, li);
        list?.insertBefore(li, askTile);
      }
      paintDay(li, d);
    }
    flag("data-soon-site", shown.size > 0);
  };

  let timer = 0;
  let last: UpcomingView | null = null;
  const apply = (view: UpcomingView) => {
    const unsealed = view.known && !view.dated.some((d) => d.sealed);
    const since = typeof view.launched === "number" ? view.launched * 1000 : null;
    const ask = since !== null && Date.now() >= since + HOUR;
    flag("data-soon-unsealed", unsealed);
    flag("data-soon-ask", ask);
    if (view.known) siteDays(view);
    const title = !ask ? "way" : shown.size > 0 ? "horizon" : "request";
    name(title);
    window.clearTimeout(timer);
    if (since !== null && !ask) timer = window.setTimeout(() => apply(view), since + HOUR - Date.now() + 1000);
    last = view;
    try {
      localStorage.setItem(KEY, JSON.stringify({ unsealed, ask, title }));
    } catch {}
  };
  try {
    const kept = JSON.parse(localStorage.getItem(KEY) ?? "null");
    if (kept && typeof kept.title === "string") name(kept.title);
  } catch {}
  const refresh = async (ask: Promise<UpcomingView>) => {
    try {
      apply(await ask);
    } catch {}
  };
  void refresh(upcomingOnce());
  const looked = () => {
    if (engine.state.route === "home" && last) apply(last);
  };
  engine.on("route", looked);
  window.addEventListener("focus", looked);
  engine.on("source", () => {
    if (engine.state.catalog && last?.launched == null) void refresh(bridge.siteUpcoming(false));
  });
  let on: boolean | null = null;
  void askSite().then((given) => {
    on ??= given;
  });
  engine.on("prefs", ({ prefs }) => {
    if (on === null) return;
    const now = prefs.ask_site === true;
    const was = on;
    on = now;
    if (!was && now && !askedRun) {
      askedRun = true;
      void refresh(bridge.siteUpcoming(true));
    }
  });

  const review = document.querySelector<HTMLButtonElement>("[data-soon-review]");
  review?.addEventListener("click", () => {
    const address = review.dataset.soonReview ?? "";
    if (address) void bridge.openWeb(address).catch(() => undefined);
  });
  const starMenu = document.querySelector<HTMLDetailsElement>("[data-soon-star-tile] details");
  starMenu?.addEventListener("click", (event) => {
    const pick = event.target instanceof Element ? event.target.closest<HTMLButtonElement>("[data-star]") : null;
    const address = pick?.dataset.star ?? "";
    if (!address) return;
    starMenu.open = false;
    void bridge.openWeb(address).catch(() => undefined);
  });

  const dialog = document.querySelector<HTMLDialogElement>("[data-request]");
  const openers = Array.from(document.querySelectorAll<HTMLButtonElement>("[data-soon-ask-open]"));
  let opener = openers[0];
  const nameIn = dialog?.querySelector<HTMLInputElement>("[data-request-name]") ?? null;
  const useIn = dialog?.querySelector<HTMLTextAreaElement>("[data-request-use]") ?? null;
  const linkIn = dialog?.querySelector<HTMLInputElement>("[data-request-link]") ?? null;
  const go = dialog?.querySelector<HTMLButtonElement>("[data-request-go]") ?? null;
  const say = dialog?.querySelector<HTMLElement>("[data-request-say]") ?? null;
  if (!dialog || !opener || !nameIn || !useIn || !linkIn || !go) return;

  const check = () => {
    const link = linkIn.value.trim();
    const good = linkOk(link);
    if (linkIn.getAttribute("aria-invalid") !== String(!good)) linkIn.setAttribute("aria-invalid", String(!good));
    put(say, good ? " " : t("Give the full address, starting with https://"));
    const off = nameIn.value.trim() === "" || !good;
    if (go.disabled !== off) go.disabled = off;
  };
  for (const button of openers) {
    button.addEventListener("click", () => {
      opener = button;
      check();
      if (!dialog.open) dialog.showModal();
      nameIn.focus();
    });
  }
  for (const field of [nameIn, useIn, linkIn]) field.addEventListener("input", check);
  dialog.addEventListener("click", (event) => {
    if (event.target === dialog) dialog.close();
  });
  dialog.querySelector("[data-request-cancel]")?.addEventListener("click", () => dialog.close());
  dialog.addEventListener("close", () => opener.focus());
  dialog.addEventListener("keydown", (event) => {
    if (event.key !== "Tab") return;
    const stops = Array.from(dialog.querySelectorAll<HTMLElement>("input, textarea, button:not([disabled])"));
    const first = stops[0];
    const last = stops[stops.length - 1];
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last?.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first?.focus();
    }
  });
  dialog.querySelector("form")?.addEventListener("submit", (event) => {
    event.preventDefault();
    check();
    if (go.disabled) return;
    void bridge.openWeb(requestAddress(nameIn.value, useIn.value, linkIn.value.trim())).catch(() => undefined);
    dialog.close();
  });
}
