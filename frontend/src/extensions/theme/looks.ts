export interface Look {
  id: string;
  label: string;
  light?: true;
  black?: true;
}

export const LOOKS: readonly Look[] = [
  { id: "form-dark", label: "FORM-DARK", black: true },
  { id: "studio", label: "Studio Dark" },
  { id: "nodemode-dark", label: "NodeMode Dark" },
  { id: "light", label: "Light", light: true },
  { id: "github-dark", label: "Harbor Dark" },
  { id: "midnight", label: "Midnight Blue" },
  { id: "forest", label: "Forest" },
  { id: "ember", label: "Ember" },
  { id: "violet", label: "Violet Haze" },
  { id: "slate", label: "Slate" },
  { id: "mono", label: "Mono Ink" },
  { id: "sand", label: "Sand", light: true },
  { id: "ocean", label: "Deep Ocean" },
  { id: "rose", label: "Rose Noir" },
  { id: "terminal", label: "Terminal Green" },
  { id: "contrast", label: "High Contrast" },
  { id: "amoled", label: "AMOLED Black", black: true },
  { id: "paper", label: "Paper", light: true },
  { id: "mist", label: "Mist", light: true },
  { id: "sage", label: "Sage", light: true },
  { id: "blossom", label: "Blossom", light: true },
  { id: "graphite", label: "Graphite" },
  { id: "dusk", label: "Dusk" },
  { id: "fjord", label: "Fjord" },
  { id: "aurora", label: "Aurora" },
  { id: "cocoa", label: "Cocoa" },
];

const PREFIX = "look:";

export const lookMode = (look: Look): string => PREFIX + look.id;

export const lookOf = (mode: unknown): Look | undefined => (typeof mode === "string" && mode.startsWith(PREFIX) ? LOOKS.find((look) => lookMode(look) === mode) : undefined);
