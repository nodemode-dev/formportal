import { pickBridge } from "../../bridge/index.ts";
import { t } from "../../i18n/index.ts";
import type { Extension } from "../registry.ts";

export const menuEntry: Extension = {
  id: "menu-entry",
  setup(engine) {
    const row = document.querySelector<HTMLElement>("[data-menu-entry-row]");
    const box = document.querySelector<HTMLInputElement>("[data-menu-entry]");
    const bridge = pickBridge();

    const show = (on: boolean) => {
      if (box && box.checked !== on) box.checked = on;
    };

    engine.command("menu.entry.set", async (arg) => {
      const on = arg === true;
      if (box) box.disabled = true;
      try {
        const outcome = await bridge.setDesktopEntry(on);
        show(on);
        if (outcome === "failed") engine.setNotice(t("FormPortal could not write its applications menu entry."), "fault", "system");
        else engine.setNotice(on ? t("FormPortal is in your applications menu.") : t("FormPortal was taken out of your applications menu. You can add it again in Preferences, General."), "info", "system");
      } catch (error) {
        show(!on);
        engine.setNotice(t("The applications menu entry could not be changed: {error}", { error: String(error) }), "fault", "system");
      } finally {
        if (box) box.disabled = false;
      }
    });
    box?.addEventListener("change", () => void engine.dispatch("menu.entry.set", box.checked));

    bridge.desktopEntry().then(
      (status) => {
        if (row && row.hidden === status.appimage) row.hidden = !status.appimage;
        show(status.enabled);
        if (status.outcome === "added") {
          engine.setNotice(t("FormPortal was added to your applications menu. You can remove it now or turn this off at any time in Preferences."), "info", "system", { label: t("Remove"), command: "menu.entry.set", arg: false });
        }
      },
      () => undefined,
    );
  },
};
