import { mediaSrc } from "../lib/api";

export interface Crop {
  cx: number; // 0..1
  cy: number; // 0..1
  zoom: number;
}

export function parseCrop(raw?: string | null): Crop | null {
  if (!raw) return null;
  try {
    const c = JSON.parse(raw);
    if (typeof c.cx === "number" && typeof c.cy === "number") return { cx: c.cx, cy: c.cy, zoom: c.zoom ?? 4 };
  } catch {
    /* ignore */
  }
  return null;
}

/** Magnified aim reference cut from the real aiming screenshot (no generated imagery). */
export function Magnified({ path, crop }: { path: string; crop: Crop }) {
  const src = mediaSrc(path);
  const z = crop.zoom;
  // Position so that (cx, cy) is centred in the box.
  const px = ((crop.cx * z - 0.5) / (z - 1)) * 100;
  const py = ((crop.cy * z - 0.5) / (z - 1)) * 100;
  return (
    <div
      style={{
        width: "100%", height: "100%", backgroundImage: `url("${src}")`, backgroundSize: `${z * 100}%`,
        backgroundPosition: `${Math.min(100, Math.max(0, px))}% ${Math.min(100, Math.max(0, py))}%`,
        backgroundRepeat: "no-repeat", position: "relative", imageRendering: "auto",
      }}
    >
      <div style={{ position: "absolute", left: "50%", top: "50%", width: 18, height: 18, marginLeft: -9, marginTop: -9, border: "2px solid #ff7a1a", borderRadius: "50%" }} />
    </div>
  );
}
