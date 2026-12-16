// Tile accent colours per map (decorative only; no game imagery is shipped).
const HUES: Record<string, string> = {
  ancient: "rgba(64, 168, 120, 0.35)",
  anubis: "rgba(214, 170, 80, 0.35)",
  cache: "rgba(120, 160, 90, 0.32)",
  inferno: "rgba(220, 110, 60, 0.35)",
  nuke: "rgba(90, 160, 220, 0.32)",
  mirage: "rgba(220, 180, 110, 0.28)",
  dust2: "rgba(210, 170, 110, 0.28)",
  overpass: "rgba(110, 170, 160, 0.3)",
  train: "rgba(150, 150, 170, 0.3)",
  vertigo: "rgba(120, 140, 220, 0.32)",
};
export const tileStyle = (id: string) => ({ ["--tile-a" as string]: HUES[id] ?? "rgba(255,122,26,0.25)" });
