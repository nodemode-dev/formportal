import { t } from "../../i18n/index.ts";
import { readScale, setScale, syncScale, UI_SCALE_EVENT, zoomIn, zoomOut, zoomReset } from "../../ui-scale.ts";
import type { Extension } from "../registry.ts";

export const MENU_EVENT = "formportal:zoom";

export const scale: Extension = {
  id: "scale",
  setup(engine) {
    const buttons = Array.from(document.querySelectorAll<HTMLButtonElement>("[data-scale-set]"));
    const custom = document.querySelector<HTMLInputElement>("[data-scale-custom]");

    const paint = (value: number) => {
      for (const b of buttons) {
        const on = String(Math.abs(Number(b.dataset.scaleSet) - value) < 0.001);
        if (b.getAttribute("aria-pressed") !== on) b.setAttribute("aria-pressed", on);
      }
      const percent = String(Math.round(value * 100));
      if (custom && custom.value !== percent) custom.value = percent;
    };
    const run = (work: () => Promise<number>): Promise<void> =>
      work().then(
        () => undefined,
        (error) => {
          paint(readScale());
          engine.setNotice(t("The interface size could not be changed: {error}", { error: String(error) }), "fault", "system");
        },
      );

    engine.command("view.zoomIn", () => run(zoomIn));
    engine.command("view.zoomOut", () => run(zoomOut));
    engine.command("view.zoomReset", () => run(zoomReset));
    document.addEventListener(UI_SCALE_EVENT, (event) => paint((event as CustomEvent<{ scale: number }>).detail.scale));
    document.addEventListener(MENU_EVENT, (event) => {
      const which = (event as CustomEvent<string>).detail;
      void engine.dispatch(which === "in" ? "view.zoomIn" : which === "out" ? "view.zoomOut" : "view.zoomReset");
    });
    for (const b of buttons) b.addEventListener("click", () => void run(() => setScale(Number(b.dataset.scaleSet))));
    custom?.addEventListener("change", () => {
      const percent = Number(custom.value);
      if (custom.value.trim() === "" || !Number.isFinite(percent)) paint(readScale());
      else void run(() => setScale(percent / 100));
    });
    paint(readScale());
    void syncScale().then(paint, () => undefined);
  },
};
