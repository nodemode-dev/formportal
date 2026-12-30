import { pickBridge } from "../../bridge/index.ts";
import { versionNewer } from "../../engine/index.ts";
import type { BenchApp, BenchAxis, BenchGrade, BenchmarksView, BenchPlace, Channel } from "../../engine/types.ts";
import { language, t } from "../../i18n/index.ts";
import { liveNow } from "../live/index.ts";
import type { Extension } from "../registry.ts";

const OLD_DAYS = 45;
const DAY = 86_400_000;
const AXES = ["parity", "beyond"] as const;
type AxisName = (typeof AXES)[number];
type SortKey = "name" | "version" | "against" | "parity" | "parity-rank" | "beyond" | "beyond-rank";

const write = (node: Element | null | undefined, text: string) => {
  if (node && node.textContent !== text) node.textContent = text;
};
const show = (node: HTMLElement | null | undefined, on: boolean) => {
  if (node && node.hidden === on) node.hidden = !on;
};
const flag = (node: Element, name: string, on: boolean) => {
  if (node.hasAttribute(name) !== on) node.toggleAttribute(name, on);
};
const field = (root: Element | null | undefined, name: string) => root?.querySelector<HTMLElement>(`[data-b="${name}"]`) ?? null;

const day = (iso: string, month: "long" | "short" = "long"): string => {
  const at = new Date(`${iso.slice(0, 10)}T12:00:00`);
  return Number.isNaN(at.getTime()) ? iso : at.toLocaleDateString(language(), { day: "numeric", month, year: "numeric" });
};
const percent = (pct: number | null | undefined): string => (typeof pct === "number" ? `${pct.toLocaleString(language(), { minimumFractionDigits: 1, maximumFractionDigits: 1 })}%` : "");
const ordinal = (n: number): string => {
  if (language() !== "en") return `${n}.º`;
  const tens = n % 100;
  const last = n % 10;
  if (tens >= 11 && tens <= 13) return `${n}th`;
  return `${n}${last === 1 ? "st" : last === 2 ? "nd" : last === 3 ? "rd" : "th"}`;
};
const place = (rank: number | null | undefined, of: number | null | undefined): string => (typeof rank !== "number" ? t("Not ranked") : of ? t("{rank} of {of}", { rank: ordinal(rank), of }) : ordinal(rank));

const bar = (box: HTMLElement | null, pct: number | null | undefined) => {
  const value = typeof pct === "number" ? (pct / 100).toFixed(4) : "0";
  if (box && box.style.getPropertyValue("--p") !== value) box.style.setProperty("--p", value);
};

const meter = (cell: HTMLElement | null, score: BenchPlace | BenchAxis | null | undefined) => {
  if (!cell) return;
  bar(cell, score?.pct);
  flag(cell, "data-none", typeof score?.pct !== "number");
  write(cell.querySelector("[data-pct]"), typeof score?.pct === "number" ? percent(score.pct) : t("Not graded"));
};

const cell = (name: string, cls = ""): HTMLTableCellElement => {
  const td = document.createElement("td");
  td.dataset.b = name;
  if (cls) td.className = cls;
  return td;
};

const meterCell = (name: string): HTMLTableCellElement => {
  const td = cell(name);
  const box = document.createElement("span");
  const line = document.createElement("span");
  const pct = document.createElement("span");
  box.className = "bm-cell";
  line.className = "bm-bar";
  line.setAttribute("aria-hidden", "true");
  line.append(document.createElement("i"));
  pct.className = "bm-pct";
  pct.dataset.pct = "";
  box.append(line, pct);
  td.append(box);
  return td;
};

const keyed = (body: HTMLElement | null, keys: string[], make: (key: string) => HTMLElement, paint: (row: HTMLElement, at: number) => void) => {
  if (!body) return;
  const have = new Map(Array.from(body.children, (row) => [(row as HTMLElement).dataset.key ?? "", row as HTMLElement]));
  for (const [key, row] of have) if (!keys.includes(key)) row.remove();
  keys.forEach((key, at) => {
    let row = have.get(key);
    if (!row) {
      row = make(key);
      row.dataset.key = key;
    }
    paint(row, at);
    if (body.children[at] !== row) body.insertBefore(row, body.children[at] ?? null);
  });
};

export const benchmarks: Extension = {
  id: "benchmarks",
  setup(engine) {
    const pane = document.querySelector<HTMLElement>('[data-pane="benchmarks"]');
    const table = pane?.querySelector<HTMLTableElement>("[data-bench-table]");
    const body = table?.tBodies[0];
    if (!pane || !table || !body) return;
    const bridge = pickBridge();
    const rows = Array.from(body.querySelectorAll<HTMLElement>("[data-bench-row]"));
    const heads = Array.from(table.querySelectorAll<HTMLButtonElement>("[data-bench-sort]"));
    const query = pane.querySelector<HTMLInputElement>("[data-bench-query]");
    const empty = pane.querySelector<HTMLElement>("[data-bench-empty]");
    const count = pane.querySelector<HTMLElement>("[data-bench-count]");
    const says = Array.from(document.querySelectorAll<HTMLElement>("[data-bench-say]"));
    const agains = Array.from(document.querySelectorAll<HTMLButtonElement>("[data-bench-again]"));
    const compare = new Intl.Collator(language(), { sensitivity: "base", numeric: true }).compare;
    let view: BenchmarksView | null = null;
    let apps = new Map<string, BenchApp>();
    let sort: { key: SortKey; up: boolean } = { key: "name", up: true };
    let asked = false;
    let busy = false;

    const newer = (id: string, graded: string): "newer" | "ahead" | null => {
      const out = engine.view(id, "stable").version;
      if (!out) return null;
      return versionNewer(out, graded) ? "newer" : versionNewer(graded, out) ? "ahead" : null;
    };

    const listed = (id: string): boolean => {
      const known = (document.documentElement.getAttribute("data-live") ?? "") !== "";
      return id === "formai" || (known ? liveNow(id) : apps.has(id));
    };

    const value = (id: string, key: SortKey): string | number | null => {
      const app = apps.get(id);
      if (key === "name") return engine.name(id);
      if (!app) return null;
      if (key === "version") return app.current.version;
      if (key === "against") return app.against;
      const axis = key.startsWith("parity") ? app.current.parity : app.current.beyond;
      return (key.endsWith("-rank") ? axis?.rank : axis?.pct) ?? null;
    };

    const order = () => {
      const sorted = [...rows].sort((a, b) => {
        const x = value(a.dataset.benchRow ?? "", sort.key);
        const y = value(b.dataset.benchRow ?? "", sort.key);
        if (x === null || y === null) {
          if (x !== y) return x === null ? 1 : -1;
        } else {
          const by = typeof x === "number" && typeof y === "number" ? x - y : compare(String(x), String(y));
          if (by !== 0) return sort.up ? by : -by;
        }
        return compare(engine.name(a.dataset.benchRow ?? ""), engine.name(b.dataset.benchRow ?? ""));
      });
      sorted.forEach((row, at) => {
        if (body.children[at] !== row) body.insertBefore(row, body.children[at]);
      });
      for (const head of heads) {
        const on = head.dataset.benchSort === sort.key;
        const th = head.closest("th");
        const state = on ? (sort.up ? "ascending" : "descending") : "none";
        if (th && th.getAttribute("aria-sort") !== state) th.setAttribute("aria-sort", state);
      }
    };

    const filter = () => {
      const words = (query?.value ?? "").trim().toLowerCase().split(/\s+/).filter(Boolean);
      let hits = 0;
      for (const row of rows) {
        const id = row.dataset.benchRow ?? "";
        const app = apps.get(id);
        const text = `${engine.name(id)} ${id} ${app?.against ?? ""}`.toLowerCase();
        const hit = words.every((w) => text.includes(w));
        if (row.hidden === hit) row.hidden = !hit;
        if (hit && listed(id)) hits += 1;
      }
      show(empty, hits === 0);
    };

    const paintRow = (row: HTMLElement) => {
      const id = row.dataset.benchRow ?? "";
      const app = apps.get(id);
      flag(row, "data-graded", Boolean(app));
      write(field(row, "version"), app?.current.version ?? "");
      const beside = app ? (app.against ?? t("its open rivals")) : "";
      write(field(row, "against"), beside);
      if (row.title !== beside) row.title = beside;
      write(field(row, "under"), !app ? t("Not graded yet") : app.against ? t("Instead of {x}", { x: app.against }) : t("Compared with its open rivals"));
      const due = app && newer(id, app.current.version) === "newer" ? t("{version} is out", { version: engine.view(id, "stable").version ?? "" }) : "";
      write(field(row, "due"), app && !app.current.comparable ? t("Older rules") : due);
      for (const axis of AXES) {
        meter(field(row, axis), app?.current[axis]);
        write(field(row, `${axis}-rank`), app ? place(app.current[axis]?.rank, app.current[axis]?.of) : "");
      }
    };

    const statusLine = (): string => {
      if (!view) return "";
      const date = day(view.scores.built);
      const age = Math.floor((Date.now() - Date.parse(`${view.scores.built.slice(0, 10)}T12:00:00Z`)) / DAY);
      const first =
        view.state === "unreachable"
          ? t("formai.tools could not be reached. These are the scores of {date}.", { date })
          : view.state === "unreadable"
            ? t("formai.tools has no scores FormPortal can read right now. These are the scores of {date}.", { date })
            : view.state === "off"
              ? t("FormPortal does not ask formai.tools here. These are the scores of {date}.", { date })
              : view.source === "bundled"
                ? view.state === "current"
                  ? t("formai.tools has nothing newer than the scores of {date}.", { date })
                  : t("Scores of {date}, built into this FormPortal.", { date })
                : t("Scores of {date}, read from formai.tools on {when}.", { date, when: new Date(view.checked * 1000).toLocaleString(language(), { dateStyle: "medium", timeStyle: "short" }) });
      return age > OLD_DAYS ? `${first} ${t("They are {n} days old, so newer versions may score differently.", { n: age })}` : first;
    };

    const paintSay = () => {
      const text = statusLine();
      const fault = view?.state === "unreachable" || view?.state === "unreadable";
      for (const say of says) {
        write(say, text);
        flag(say, "data-fault", fault);
      }
      for (const again of agains) if (again.disabled !== busy) again.disabled = busy;
    };

    const paintCount = () => {
      const graded = rows.filter((row) => listed(row.dataset.benchRow ?? "")).map((row) => apps.get(row.dataset.benchRow ?? "")).filter((a): a is BenchApp => a !== undefined);
      const first = (axis: AxisName) => graded.filter((a) => a.current[axis]?.rank === 1).length;
      write(count, graded.length ? t("{n} apps graded. Among the open apps compared, {parity} are first in Parity and {beyond} in Beyond.", { n: graded.length, parity: first("parity"), beyond: first("beyond") }) : "");
    };

    const bench = (): Channel | null => (["stable", "beta"] as const).find((channel) => engine.installs.has(engine.key("formbench", channel))) ?? null;

    const rivalRow = () => {
      const row = document.createElement("tr");
      const name = document.createElement("th");
      name.scope = "row";
      name.dataset.b = "name";
      row.append(name, cell("version", "mono"), meterCell("parity"), cell("parity-rank", "bm-rank"), meterCell("beyond"), cell("beyond-rank", "bm-rank"));
      return row;
    };

    const gradeRow = () => {
      const row = document.createElement("tr");
      const name = document.createElement("th");
      const version = document.createElement("span");
      const mark = document.createElement("span");
      name.scope = "row";
      version.className = "mono";
      version.dataset.b = "version";
      mark.className = "chip bm-mark";
      mark.dataset.b = "mark";
      name.append(version, mark);
      row.append(name, cell("date"));
      for (const axis of AXES) {
        const score = meterCell(axis);
        const change = document.createElement("span");
        change.className = "bm-change mono";
        change.dataset.b = `${axis}-change`;
        score.querySelector(".bm-cell")?.append(change);
        row.append(score, cell(`${axis}-rank`, "bm-rank"));
      }
      return row;
    };

    const change = (node: HTMLElement | null, now: BenchAxis | null, before: BenchGrade | undefined, axis: AxisName) => {
      if (!node) return;
      const then = before?.[axis]?.total === now?.total ? before?.[axis]?.pct : null;
      const by = typeof now?.pct === "number" && typeof then === "number" ? Math.round((now.pct - then) * 10) / 10 : null;
      write(node, by === null ? "" : by > 0 ? `+${by.toLocaleString(language(), { minimumFractionDigits: 1 })}` : by.toLocaleString(language(), { minimumFractionDigits: 1 }));
      const way = by === null || by === 0 ? null : by > 0 ? "up" : "down";
      if (way) node.dataset.way = way;
      else delete node.dataset.way;
      const title = by === null ? "" : t("Points against {version}", { version: before?.version ?? "" });
      if (node.title !== title) node.title = title;
    };

    const paintApp = (id: string) => {
      const box = document.querySelector<HTMLElement>(`[data-bench-app="${id}"]`);
      if (!box || !view) return;
      const app = apps.get(id);
      const name = engine.name(id);
      const root = box.closest<HTMLElement>(".pane-app");
      write(root?.querySelector("[data-bench-fact]"), app ? AXES.filter((axis) => typeof app.current[axis]?.pct === "number").map((axis) => `${axis === "parity" ? t("Parity") : t("Beyond")} ${percent(app.current[axis]?.pct)}`).join(" · ") : t("Not graded yet"));
      flag(box, "data-graded", Boolean(app));
      const channel = bench();
      show(box.querySelector<HTMLElement>("[data-bench-bench]"), channel !== null && Boolean(app));
      if (!app) {
        write(field(box, "say"), t("{app} has not been graded yet. Its scores show here once formai.tools has them.", { app: name }));
        write(field(box, "due"), "");
        return;
      }
      const { current, history, against, rivals } = app;
      const subject = { app: name, version: current.version, date: day(current.date) };
      write(field(box, "say"), against ? t("{app} {version} beside {against} and its open rivals, check by check. Graded on {date}.", { ...subject, against }) : t("{app} {version} beside its open rivals, check by check. Graded on {date}.", subject));
      const out = engine.view(id, "stable").version ?? "";
      const state = newer(id, current.version);
      write(field(box, "due"), state === "newer" ? t("{app} {out} is out. These scores are for {version}, so a new check is due.", { app: name, out, version: current.version }) : state === "ahead" ? t("Graded ahead of its release: the newest {app} here is {out}.", { app: name, out }) : "");
      write(field(box, "parity-what"), against ? t("Of the features {against} has, the share {app} has too", { against, app: name }) : t("Of the features expected here, the share {app} has", { app: name }));
      write(field(box, "beyond-what"), against ? t("Of the features {against} lacks, the share {app} has", { against, app: name }) : t("Of the features past those, the share {app} has", { app: name }));
      for (const axis of AXES) {
        const card = box.querySelector<HTMLElement>(`[data-bench-axis="${axis}"]`);
        const score = current[axis];
        meter(card, score);
        write(field(card, "rank"), score ? (typeof score.rank === "number" ? t("{place} open apps", { place: place(score.rank, score.of) }) : t("Not ranked")) : "");
        const counts = score ? [t("{n} full", { n: score.full }), t("{n} partial", { n: score.partial }), t("{n} missing", { n: score.none }), ...(score.untested ? [t("{n} not tested", { n: score.untested })] : [])] : [];
        write(field(card, "counts"), score ? t("{list} of {total} checks", { list: counts.join(", "), total: score.total }) : "");
      }
      const lanes = [{ id, name, version: current.version, parity: current.parity as BenchPlace | null, beyond: current.beyond as BenchPlace | null }, ...rivals].sort((a, b) => (a.parity?.rank ?? Infinity) - (b.parity?.rank ?? Infinity) || (b.parity?.pct ?? -1) - (a.parity?.pct ?? -1) || compare(a.name, b.name));
      keyed(box.querySelector("[data-bench-rivals]"), lanes.map((r) => r.id), rivalRow, (row, at) => {
        const rival = lanes[at];
        flag(row, "data-own", rival.id === id);
        write(field(row, "name"), rival.name);
        write(field(row, "version"), rival.version ?? "");
        for (const axis of AXES) {
          meter(field(row, axis), rival[axis]);
          write(field(row, `${axis}-rank`), rival[axis] ? place(rival[axis]?.rank, null) : "");
        }
      });
      const grades = [current, ...history];
      keyed(box.querySelector("[data-bench-earlier]"), grades.map((g) => g.version), gradeRow, (row, at) => {
        const grade = grades[at];
        const before = grade.comparable && grades[at + 1]?.comparable ? grades[at + 1] : undefined;
        flag(row, "data-own", at === 0);
        flag(row, "data-older", !grade.comparable);
        write(field(row, "version"), grade.version);
        write(field(row, "mark"), !grade.comparable ? t("Older rules") : at === 0 ? t("Current") : "");
        write(field(row, "date"), day(grade.date, "short"));
        for (const axis of AXES) {
          meter(field(row, axis), grade[axis]);
          change(field(row, `${axis}-change`), grade[axis], before, axis);
          write(field(row, `${axis}-rank`), grade[axis] ? place(grade[axis]?.rank, grade[axis]?.of) : "");
        }
      });
      const past = grades.filter((g) => !g.comparable).map((g) => g.version);
      const grown = grades.slice(1).flatMap((before, at) =>
        AXES.flatMap((axis) => {
          const then = before[axis];
          const now = grades[at][axis];
          if (!before.comparable || !grades[at].comparable || !then || !now || then.total === now.total) return [];
          return [t("{axis} had {before} checks for {older} and {now} for {version}, so no change in points is shown.", { axis: axis === "parity" ? t("Parity") : t("Beyond"), before: then.total, older: before.version, now: now.total, version: grades[at].version })];
        }),
      );
      write(field(box, "grown"), grown.join(" "));
      write(
        field(box, "rules"),
        history.length === 0 ? t("No earlier version has been graded.") : past.length === 0 ? "" : past.length === 1 ?t("{version} was graded under older rules, so its numbers are not comparable with today's.", { version: past[0] }) : t("{versions} were graded under older rules, so their numbers are not comparable with today's.", { versions: new Intl.ListFormat(language()).format(past) }),
      );
    };

    const here = () => (engine.state.route.startsWith("app-") ? engine.state.route.slice(4) : "");

    const paint = () => {
      rows.forEach(paintRow);
      order();
      filter();
      paintCount();
      paintSay();
      if (here()) paintApp(here());
    };

    const take = (next: BenchmarksView) => {
      view = next;
      apps = new Map(next.scores.apps.map((app) => [app.id, app]));
      paint();
    };

    const ask = async (again: boolean) => {
      if (busy) return;
      asked = true;
      busy = again;
      paintSay();
      try {
        take(await bridge.benchmarks(true, again));
      } catch {
        if (view) take({ ...view, state: "unreachable" });
      } finally {
        busy = false;
        paintSay();
      }
    };

    const looked = () => {
      const id = here();
      const open = engine.state.route === "benchmarks" || (id !== "" && document.querySelector<HTMLElement>(`[data-pane="app-${id}"]`)?.dataset.tab === "benchmark");
      if (open && !asked) void ask(false);
    };

    const openApp = (id: string) => {
      const page = document.querySelector<HTMLElement>(`[data-pane="app-${id}"]`);
      if (page && liveNow(id)) {
        page.querySelector<HTMLButtonElement>('[data-tab-to="benchmark"]')?.click();
        void engine.dispatch("route.go", `app-${id}`);
        return;
      }
      const address = apps.get(id)?.page;
      if (address) void engine.dispatch("web.open", address);
    };

    body.addEventListener("click", (event) => {
      const row = event.target instanceof Element ? event.target.closest<HTMLElement>("[data-bench-row]") : null;
      if (row) openApp(row.dataset.benchRow ?? "");
    });
    for (const head of heads) {
      head.addEventListener("click", () => {
        const key = (head.dataset.benchSort ?? "name") as SortKey;
        sort = sort.key === key ? { key, up: !sort.up } : { key, up: key !== "parity" && key !== "beyond" };
        order();
      });
    }
    query?.addEventListener("input", filter);
    query?.addEventListener("keydown", (event) => {
      if (event.key !== "Escape" || !query.value) return;
      query.value = "";
      filter();
    });
    for (const again of agains) again.addEventListener("click", () => void ask(true));
    for (const button of document.querySelectorAll<HTMLElement>("[data-bench-tab]")) {
      button.addEventListener("click", () => button.closest(".pane-app")?.querySelector<HTMLButtonElement>('[data-tab-to="benchmark"]')?.click());
    }
    for (const button of document.querySelectorAll<HTMLElement>('[data-tab-to="benchmark"]')) button.addEventListener("click", looked);
    for (const button of document.querySelectorAll<HTMLElement>("[data-bench-test]")) {
      button.addEventListener("click", () => {
        const channel = bench();
        if (channel) void engine.dispatch("app.open", { product: "formbench", channel });
      });
    }

    engine.on("route", () => {
      if (here()) paintApp(here());
      looked();
    });
    engine.on("source", () => {
      if (view) paint();
    });
    engine.on("install", ({ key }) => {
      if (key.startsWith("formbench:") && here()) paintApp(here());
    });

    void bridge.benchmarks(false, false).then((kept) => {
      if (!view) take(kept);
      looked();
    }, () => undefined);
  },
};
