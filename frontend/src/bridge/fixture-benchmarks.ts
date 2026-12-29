import bundled from "../../../core/data/scores.json";
import type { BenchmarksView } from "../engine/types.ts";

const mode = new URLSearchParams(window.location.search).get("scores") ?? "bundled";
const ALIAS: Record<string, string> = { formportal: "formai", formskill: "formskills" };
const own = bundled as unknown as BenchmarksView["scores"];
const scores: BenchmarksView["scores"] = { ...own, apps: own.apps.map((a) => ({ ...a, id: ALIAS[a.id] ?? a.id })) };
let checked = 0;

export async function benchmarksFixture(ask: boolean, again: boolean): Promise<BenchmarksView> {
  if (!ask) return { scores, source: "bundled", state: "kept", checked: 0 };
  const w = window as unknown as Record<string, number | undefined>;
  w.__benchmarksCalls = (w.__benchmarksCalls ?? 0) + 1;
  await new Promise<void>((done) => window.setTimeout(done, again ? 500 : 200));
  if (mode === "bundled") return { scores, source: "bundled", state: "kept", checked: 0 };
  if (mode === "unreachable" || mode === "unreadable" || mode === "off") return { scores, source: "bundled", state: mode, checked: 0 };
  if (mode === "old") return { scores: { ...scores, built: "2026-09-01" }, source: "bundled", state: "unreachable", checked: 0 };
  const answer = await fetch(mode);
  if (!answer.ok) return { scores, source: "bundled", state: "unreadable", checked: 0 };
  const given = (await answer.json()) as BenchmarksView["scores"];
  checked = Math.floor(Date.now() / 1000);
  return { scores: { ...given, apps: given.apps.map((a) => ({ ...a, id: ALIAS[a.id] ?? a.id })) }, source: "site", state: "current", checked };
}
