import { t } from "../../i18n/index.ts";
import type { Bridge } from "../../bridge/index.ts";

export function wireNotices(bridge: Bridge): void {
  const section = document.querySelector<HTMLDetailsElement>("[data-notices]");
  const text = section?.querySelector<HTMLElement>("[data-notices-text]");
  if (!section || !text) return;
  const failed = t("The notices could not be loaded. THIRD-PARTY-NOTICES.txt beside the app holds the same text.");
  let asked = false;
  section.addEventListener("toggle", () => {
    if (!section.open || asked) return;
    asked = true;
    const load = bridge.notices ? bridge.notices() : Promise.reject(new Error("no notices in this build"));
    load
      .then((body) => {
        text.textContent = body;
      })
      .catch(() => {
        asked = false;
        text.textContent = failed;
      });
  });
}
