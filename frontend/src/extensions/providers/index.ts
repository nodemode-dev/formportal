import type { ModelProvider, ModelProvidersView } from "../../engine/types.ts";
import { t } from "../../i18n/index.ts";
import { pickBridge } from "../../bridge/index.ts";
import type { Extension } from "../registry.ts";

const LOCAL = new Set(["ollama", "lmstudio"]);
const BLANK = " ";

const editable = (p: ModelProvider) => p.kind === "custom" || LOCAL.has(p.id);

export const providers: Extension = {
  id: "providers",
  setup(engine) {
    const box = document.querySelector<HTMLElement>("[data-model]");
    const dialog = document.querySelector<HTMLDialogElement>("[data-prefs]");
    if (!box || !dialog) return;
    const on = box.querySelector<HTMLInputElement>("[data-model-on]");
    const pick = box.querySelector<HTMLSelectElement>("[data-model-provider]");
    const nameRow = box.querySelector<HTMLElement>("[data-model-name-row]");
    const name = box.querySelector<HTMLInputElement>("[data-model-name]");
    const url = box.querySelector<HTMLInputElement>("[data-model-url]");
    const model = box.querySelector<HTMLInputElement>("[data-model-model]");
    const load = box.querySelector<HTMLButtonElement>("[data-model-load]");
    const choices = box.querySelector<HTMLDataListElement>("[data-model-choices]");
    const keyForm = box.querySelector<HTMLFormElement>("[data-model-key-form]");
    const key = box.querySelector<HTMLInputElement>("[data-model-key]");
    const keyRemove = box.querySelector<HTMLButtonElement>("[data-model-key-remove]");
    const status = box.querySelector<HTMLElement>("[data-model-status]");
    const add = box.querySelector<HTMLButtonElement>("[data-model-add]");
    const drop = box.querySelector<HTMLButtonElement>("[data-model-drop]");
    if (!on || !pick || !nameRow || !name || !url || !model || !load || !choices || !keyForm || !key || !keyRemove || !status || !add || !drop) return;
    const bridge = pickBridge();
    let view: ModelProvidersView | null = null;
    let saving = 0;

    const say = (text: string) => {
      const next = text || BLANK;
      if (status.textContent !== next) status.textContent = next;
    };
    const current = () => view?.providers.list.find((p) => p.id === view?.providers.active) ?? null;

    const options = () => {
      if (!view) return;
      const wanted = view.providers.list.map((p) => `${p.id}\u0000${p.name}`).join("\u0001");
      if (pick.dataset.list !== wanted) {
        pick.dataset.list = wanted;
        pick.replaceChildren(...view.providers.list.map((p) => new Option(p.name || p.id, p.id)));
      }
      if (pick.value !== view.providers.active) pick.value = view.providers.active;
    };

    const show = () => {
      const p = current();
      if (!view || !p) return;
      options();
      if (on.checked !== view.assistant.enabled) on.checked = view.assistant.enabled;
      const custom = p.kind === "custom";
      if (nameRow.hidden === custom) nameRow.hidden = !custom;
      if (document.activeElement !== name && name.value !== p.name) name.value = p.name;
      if (document.activeElement !== url && url.value !== p.base_url) url.value = p.base_url;
      if (url.readOnly === editable(p)) url.readOnly = !editable(p);
      if (document.activeElement !== model && model.value !== p.model) model.value = p.model;
      if (drop.hidden === custom) drop.hidden = !custom;
      const held = view.keys.find((k) => k.id === p.id);
      if (keyRemove.disabled === Boolean(held?.present)) keyRemove.disabled = !held?.present;
      const placeholder = held?.present ? t("A key ending in {last4} is kept. Paste another to replace it.", { last4: held.last4 ?? "" }) : t("Paste this provider's API key");
      if (key.placeholder !== placeholder) key.placeholder = placeholder;
    };

    const take = (next: ModelProvidersView) => {
      view = next;
      show();
    };

    const read = () => {
      bridge.modelProviders().then(take, (e) => say(e instanceof Error ? e.message : String(e)));
    };

    const save = (change: (v: ModelProvidersView) => void) => {
      if (!view) return;
      const next: ModelProvidersView = structuredClone(view);
      change(next);
      view = next;
      show();
      saving += 1;
      const mine = saving;
      bridge.modelProvidersSet(next.providers, next.assistant).then(
        (saved) => {
          if (mine === saving) take(saved);
          say("");
        },
        (e) => {
          say(e instanceof Error ? e.message : String(e));
          read();
        },
      );
    };

    const edit = (field: "name" | "base_url" | "model", value: string) =>
      save((v) => {
        const p = v.providers.list.find((x) => x.id === v.providers.active);
        if (p) p[field] = value.trim();
      });

    on.addEventListener("change", () => {
      save((v) => {
        v.assistant.enabled = on.checked;
      });
      engine.setNotice(on.checked ? t("FormPortal's assistant is on. Choose it in Ask your agent.") : t("FormPortal's assistant is off."), "info", "agents");
    });
    pick.addEventListener("change", () => {
      save((v) => {
        v.providers.active = pick.value;
      });
      if (choices.childElementCount) choices.replaceChildren();
    });
    name.addEventListener("change", () => edit("name", name.value));
    url.addEventListener("change", () => edit("base_url", url.value));
    model.addEventListener("change", () => edit("model", model.value));
    load.addEventListener("click", () => {
      const p = current();
      if (!p || load.disabled) return;
      load.disabled = true;
      say(t("Asking {name} for its models...", { name: p.name }));
      bridge.modelList(p.id).then(
        (list) => {
          load.disabled = false;
          choices.replaceChildren(...list.map((m) => new Option(m.id, m.id)));
          say(list.length ? t("{count} models listed; pick one in Model.", { count: String(list.length) }) : t("{name} listed no models; type the model's id.", { name: p.name }));
        },
        (e) => {
          load.disabled = false;
          say(e instanceof Error ? e.message : String(e));
        },
      );
    });
    keyForm.addEventListener("submit", (event) => {
      event.preventDefault();
      const p = current();
      const value = key.value.trim();
      if (!p || !value) return;
      bridge.modelKeySet(p.id, value).then(
        (next) => {
          key.value = "";
          take(next);
          say(t("The key for {name} is kept.", { name: p.name }));
        },
        (e) => say(e instanceof Error ? e.message : String(e)),
      );
    });
    keyRemove.addEventListener("click", () => {
      const p = current();
      if (!p) return;
      bridge.modelKeyClear(p.id).then(
        (next) => {
          take(next);
          say(t("The key for {name} was removed.", { name: p.name }));
        },
        (e) => say(e instanceof Error ? e.message : String(e)),
      );
    });
    add.addEventListener("click", () => {
      save((v) => {
        let n = 1;
        while (v.providers.list.some((p) => p.id === `custom-${n}`)) n += 1;
        const id = `custom-${n}`;
        v.providers.list.push({ id, kind: "custom", name: t("My provider"), base_url: "https://", model: "", key_ref: `provider:${id}` });
        v.providers.active = id;
      });
      name.focus();
    });
    drop.addEventListener("click", () => {
      const p = current();
      if (!p || p.kind !== "custom") return;
      void bridge.modelKeyClear(p.id).catch(() => undefined);
      save((v) => {
        v.providers.list = v.providers.list.filter((x) => x.id !== p.id);
        v.providers.active = v.providers.list[0]?.id ?? "opencode-zen";
      });
    });

    new MutationObserver(() => {
      if (dialog.open) read();
    }).observe(dialog, { attributes: true, attributeFilter: ["open"] });
    if (dialog.open) read();
  },
};
