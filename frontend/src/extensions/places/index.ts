import type { AppFolderView, GraphicsMode, GraphicsView, PlaceName, PlaceView } from "../../engine/types.ts";
import { pickBridge } from "../../bridge/index.ts";
import { t } from "../../i18n/index.ts";
import type { Extension } from "../registry.ts";

const why = (e: unknown) => String(e instanceof Error ? e.message : e);

const write = (node: Element | null | undefined, text: string) => {
  if (node && node.textContent !== text) node.textContent = text;
};

const show = (node: HTMLElement | null | undefined, on: boolean) => {
  if (node && node.hidden === on) node.hidden = !on;
};

const busy = (box: Element, on: boolean) => {
  for (const b of Array.from(box.querySelectorAll<HTMLButtonElement | HTMLInputElement>("button, input"))) if (b.disabled !== on) b.disabled = on;
};

const GRAPHICS_FOUND: Record<GraphicsMode, string> = {
  auto: "Automatic",
  standard: "Standard",
  compatibility: "Compatibility",
  software: "Software",
};

export const places: Extension = {
  id: "places",
  setup(engine) {
    const bridge = pickBridge();
    const rows = Array.from(document.querySelectorAll<HTMLElement>("[data-place]"));
    const rowIdle = new Map(rows.map((row) => [row, row.querySelector("[data-place-status]")?.textContent ?? ""]));

    const paint = (list: PlaceView[]) => {
      for (const view of list) {
        const row = rows.find((r) => r.dataset.place === view.place);
        if (!row) continue;
        write(row.querySelector("[data-place-path]"), view.path);
        show(row.querySelector<HTMLElement>("[data-place-default]"), view.custom);
      }
    };

    const change = async (row: HTMLElement, path: string | null) => {
      const place = row.dataset.place as PlaceName;
      const status = row.querySelector("[data-place-status]");
      busy(row, true);
      write(status, t("Saving..."));
      try {
        const checked = path === null ? null : await bridge.placeCheck(path);
        paint(await bridge.placeSet(place, checked));
        write(status, t("New things go here from now on."));
        const input = row.querySelector<HTMLInputElement>("[data-place-input]");
        if (input) input.value = "";
      } catch (e) {
        write(status, t("Not changed: {why}", { why: why(e) }));
      } finally {
        busy(row, false);
        window.setTimeout(() => {
          if (status?.textContent === t("New things go here from now on.")) write(status, rowIdle.get(row) ?? "");
        }, 4000);
      }
    };

    for (const row of rows) {
      const place = row.dataset.place as PlaceName;
      row.querySelector("[data-place-browse]")?.addEventListener("click", () => {
        void bridge.placePick(place).then((picked) => (picked ? change(row, picked) : undefined), () => undefined);
      });
      row.querySelector("[data-place-default]")?.addEventListener("click", () => void change(row, null));
      const input = row.querySelector<HTMLInputElement>("[data-place-input]");
      const use = () => {
        const typed = input?.value.trim() ?? "";
        if (typed) void change(row, typed);
      };
      row.querySelector("[data-place-use]")?.addEventListener("click", use);
      input?.addEventListener("keydown", (e) => {
        if (e.key === "Enter") use();
      });
    }

    const graphicsField = document.querySelector<HTMLSelectElement>("[data-graphics]");
    const graphicsFound = document.querySelector<HTMLElement>("[data-graphics-found]");
    const paintGraphics = (view: GraphicsView) => {
      if (graphicsField && graphicsField.value !== view.chosen) graphicsField.value = view.chosen;
      const card = view.detected.adapters.length ? view.detected.adapters.join(", ") : t("no card named");
      write(graphicsFound, t("Found: {card}. In use: {mode}, because {reason}.", { card, mode: t(GRAPHICS_FOUND[view.used]), reason: t(view.detected.reason) }));
    };
    graphicsField?.addEventListener("change", () => {
      void Promise.resolve(engine.dispatch("prefs.set", { graphics: graphicsField.value as GraphicsMode })).then(() => bridge.graphics().then(paintGraphics, () => undefined));
    });

    const boxes = new Map(Array.from(document.querySelectorAll<HTMLElement>("[data-app-place]")).map((box) => [box.dataset.appPlace ?? "", box]));
    const boxIdle = new Map(Array.from(boxes.values()).map((box) => [box, box.querySelector("[data-place-status]")?.textContent ?? ""]));
    const loaded = new Set<string>();
    const paintApp = (view: AppFolderView) => {
      const box = boxes.get(view.product);
      if (!box) return;
      write(box.querySelector("[data-place-path]"), view.path);
      show(box.querySelector<HTMLElement>("[data-place-default]"), view.custom);
    };
    const moveApp = async (box: HTMLElement, product: string, path: string | null) => {
      const status = box.querySelector("[data-place-status]");
      busy(box, true);
      write(status, t("Moving. This can take a while across drives."));
      try {
        const checked = path === null ? null : await bridge.placeCheck(path);
        paintApp(await bridge.appFolderMove(product, checked));
        write(status, boxIdle.get(box) ?? "");
        const input = box.querySelector<HTMLInputElement>("[data-place-input]");
        if (input) input.value = "";
        void engine.dispatch("installs.refresh");
      } catch (e) {
        write(status, t("Not moved: {why}", { why: why(e) }));
      } finally {
        busy(box, false);
      }
    };
    for (const [product, box] of boxes) {
      box.querySelector("[data-place-browse]")?.addEventListener("click", () => {
        void bridge.placePick("apps", product).then((picked) => (picked ? moveApp(box, product, picked) : undefined), () => undefined);
      });
      box.querySelector("[data-place-default]")?.addEventListener("click", () => void moveApp(box, product, null));
      const input = box.querySelector<HTMLInputElement>("[data-place-input]");
      const use = () => {
        const typed = input?.value.trim() ?? "";
        if (typed) void moveApp(box, product, typed);
      };
      box.querySelector("[data-place-use]")?.addEventListener("click", use);
      input?.addEventListener("keydown", (e) => {
        if (e.key === "Enter") use();
      });
    }
    engine.on("route", ({ route }) => {
      const product = String(route).startsWith("app-") ? String(route).slice(4) : "";
      if (!product || loaded.has(product) || !boxes.has(product)) return;
      loaded.add(product);
      void bridge.appFolder(product).then(paintApp, () => loaded.delete(product));
    });

    const ask = document.querySelector<HTMLDialogElement>("[data-location-ask]");
    const askPath = ask?.querySelector<HTMLElement>("[data-location-path]");
    const askStatus = ask?.querySelector<HTMLElement>("[data-location-status]");
    const askInput = ask?.querySelector<HTMLInputElement>("[data-location-input]");
    const askIdle = askStatus?.textContent ?? "";
    let current = "";
    let chosen: string | null = null;
    const pending = (path: string) => {
      chosen = path;
      write(askPath, path);
      write(askStatus, askIdle);
    };
    const finish = async (path: string | null, useDefault: boolean) => {
      if (!ask) return;
      busy(ask, true);
      write(askStatus, t("Saving..."));
      try {
        if (useDefault) await bridge.placeSet("apps", null);
        else if (path !== null && path !== current) await bridge.placeSet("apps", path);
        await engine.dispatch("prefs.set", { location_asked: true });
        window.dispatchEvent(new Event("formportal-apps-folder"));
        void bridge.places().then(paint, () => undefined);
        ask.close();
      } catch (e) {
        write(askStatus, t("Not changed: {why}", { why: why(e) }));
      } finally {
        busy(ask, false);
      }
    };
    ask?.querySelector("[data-location-browse]")?.addEventListener("click", () => {
      void bridge.placePick("apps").then((picked) => (picked ? pending(picked) : undefined), () => undefined);
    });
    const typedPath = () => {
      const typed = askInput?.value.trim() ?? "";
      if (!typed) return;
      void bridge.placeCheck(typed).then(
        (path) => {
          pending(path);
          if (askInput) askInput.value = "";
        },
        (e) => write(askStatus, why(e)),
      );
    };
    ask?.querySelector("[data-location-check]")?.addEventListener("click", typedPath);
    askInput?.addEventListener("keydown", (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        typedPath();
      }
    });
    ask?.querySelector("[data-location-go]")?.addEventListener("click", () => void finish(chosen, false));
    ask?.querySelector("[data-location-default]")?.addEventListener("click", () => void finish(null, true));
    ask?.addEventListener("cancel", (e) => {
      e.preventDefault();
      void finish(null, false);
    });

    let first = true;
    engine.on("prefs", ({ prefs }) => {
      if (!first) return;
      first = false;
      void bridge.places().then(paint, () => undefined);
      void bridge.graphics().then(paintGraphics, () => undefined);
      if (prefs.location_asked) return;
      if (engine.installs.size > 0 || prefs.apps_folder) {
        void engine.dispatch("prefs.set", { location_asked: true });
        return;
      }
      void bridge.appsFolder().then((view) => {
        current = view.path;
        write(askPath, view.path);
        if (ask && !ask.open) ask.showModal();
      }, () => undefined);
    });
  },
};
