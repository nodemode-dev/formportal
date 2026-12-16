import { t } from "../../i18n/index.ts";
import type { Extension } from "../registry.ts";

export const assistant: Extension = {
  id: "assistant",
  setup(engine) {
    const dialog = document.querySelector<HTMLDialogElement>("[data-ask]");
    const openButton = document.querySelector<HTMLButtonElement>("[data-ask-open]");
    const agentsBox = document.querySelector<HTMLElement>("[data-ask-agents]");
    const none = document.querySelector<HTMLElement>("[data-ask-none]");
    const input = document.querySelector<HTMLTextAreaElement>("[data-ask-input]");
    const send = document.querySelector<HTMLButtonElement>("[data-ask-send]");
    const state = document.querySelector<HTMLElement>("[data-ask-state]");
    const answer = document.querySelector<HTMLElement>("[data-ask-answer]");
    const missingBox = document.querySelector<HTMLDetailsElement>("[data-ask-missing]");
    const missingList = document.querySelector<HTMLElement>("[data-ask-missing-list]");
    if (!dialog || !openButton || !agentsBox || !none || !input || !send || !state || !answer || !missingBox || !missingList) return;
    let client = "";
    let busy = false;
    let loaded = false;

    const ready = () => {
      const on = Boolean(client) && !busy && input.value.trim().length > 0;
      if (send.disabled === on) send.disabled = !on;
    };
    const say = (text: string) => {
      if (state.textContent !== text) state.textContent = text;
    };

    engine.on("assistant", ({ agents }) => {
      const present = agents.filter((a) => a.path);
      loaded = present.length > 0;
      const missing = t("FormPortal did not find Claude Code, Codex, OpenCode, Grok Build, Cursor's agent or Antigravity on this computer. It looked on your PATH, in the PATH your shell reports and in the usual install folders. Install one and sign in to it, or turn on FormPortal's assistant in Preferences, Keys, then open this again.");
      if (none.textContent !== missing) none.textContent = missing;
      const absent = agents.filter((a) => !a.path);
      missingList.replaceChildren(
        ...absent.map((a) => {
          const row = document.createElement("li");
          const label = document.createElement("b");
          label.textContent = a.label;
          row.append(label);
          if (a.hint) {
            const hint = document.createElement("code");
            hint.textContent = a.hint.replace(/^Install it with: /, "");
            row.append(" ", hint);
          }
          return row;
        }),
      );
      if (missingBox.hidden !== (absent.length === 0)) missingBox.hidden = absent.length === 0;
      agentsBox.replaceChildren(
        ...present.map((a, i) => {
          const b = document.createElement("button");
          b.type = "button";
          b.className = "seg-item";
          b.textContent = a.label;
          b.dataset.client = a.client;
          b.setAttribute("aria-pressed", String(i === 0));
          b.addEventListener("click", () => {
            client = a.client;
            for (const o of agentsBox.querySelectorAll("button")) o.setAttribute("aria-pressed", String(o === b));
            ready();
          });
          return b;
        }),
      );
      client = present[0]?.client ?? "";
      agentsBox.hidden = present.length === 0;
      none.hidden = present.length > 0;
      input.disabled = present.length === 0;
      ready();
    });

    engine.on("answer", ({ pending, answer: text, error }) => {
      busy = pending;
      dialog.toggleAttribute("data-busy", pending);
      say(pending ? t("Asking. An agent can take a minute.") : "");
      if (!pending) {
        answer.textContent = text ?? (error ? t("It could not answer: {error}", { error }) : "");
        answer.toggleAttribute("data-fault", Boolean(error));
      }
      ready();
    });

    openButton.addEventListener("click", () => {
      if (!dialog.open) dialog.showModal();
      if (!loaded) void engine.dispatch("assistant.agents");
      input.focus();
    });
    document.querySelector("[data-ask-close]")?.addEventListener("click", () => dialog.close());
    input.addEventListener("input", ready);
    input.addEventListener("keydown", (event) => {
      if (event.key === "Enter" && (event.metaKey || event.ctrlKey) && !send.disabled) send.click();
    });
    send.addEventListener("click", () => {
      const question = input.value.trim();
      if (!question || !client || busy) return;
      answer.textContent = "";
      void engine.dispatch("assistant.ask", { client, question });
    });
  },
};
