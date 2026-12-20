export interface Shipped {
  app: string;
  version: string;
  at: string;
  page?: boolean;
}

export const LAUNCH_DAY = "2026-11-05";
export const LEVELS = 5;

const DAYS = new Map<string, Intl.DateTimeFormat>();

export function dayOf(at: string | number, timeZone?: string): string | null {
  const when = new Date(at);
  if (Number.isNaN(when.getTime())) return null;
  const key = timeZone ?? "";
  let format = DAYS.get(key);
  if (!format) {
    format = new Intl.DateTimeFormat("en-CA", { year: "numeric", month: "2-digit", day: "2-digit", ...(timeZone ? { timeZone } : {}) });
    DAYS.set(key, format);
  }
  return format.format(when);
}

export function levels(counts: Map<string, number>): Map<string, number> {
  const sorted = [...counts.values()].filter((n) => n > 0).sort((a, b) => a - b);
  const out = new Map<string, number>();
  for (const [day, n] of counts) {
    if (n <= 0) continue;
    let below = 0;
    while (below < sorted.length && sorted[below] < n) below += 1;
    out.set(day, Math.min(LEVELS, 1 + Math.floor((LEVELS * below) / sorted.length)));
  }
  return out;
}
