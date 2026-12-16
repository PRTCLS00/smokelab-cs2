import { useMemo, useState } from "react";
import { prettyPlace } from "../lib/labels";
import type { MapCell } from "../lib/types";

type P3 = [number, number, number];

/** Parse "setpos x y z" into world coordinates. */
export function parseSetpos(s?: string | null): P3 | null {
  const m = s?.match(/setpos\s+(-?[\d.]+)\s+(-?[\d.]+)\s+(-?[\d.]+)/);
  return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : null;
}

const CELL = 32;

/**
 * Overhead view drawn from where players walked in parsed demos (no Valve
 * radar images needed): the throw spot, the landing spot and the recorded
 * grenade path. World y points north, so it is flipped for the screen.
 */
export function MiniMap({ cells, stand, land, path, others = [] }: {
  cells: MapCell[];
  stand?: P3 | null;
  land?: P3 | null;
  path?: P3[] | null;
  /** Paths of other pro throws of the same lineup, drawn faint. */
  others?: P3[][];
}) {
  const [whole, setWhole] = useState(false);
  const pts: P3[] = [...(path ?? []), ...(stand ? [stand] : []), ...(land ? [land] : [])];

  const map = useMemo(() => {
    if (!cells.length) return null;
    let x0 = Infinity, x1 = -Infinity, y0 = Infinity, y1 = -Infinity;
    for (const c of cells) {
      x0 = Math.min(x0, c.x); x1 = Math.max(x1, c.x); y0 = Math.min(y0, c.y); y1 = Math.max(y1, c.y);
    }
    // Place labels at the middle of each named area (largest height band only).
    const acc = new Map<string, { x: number; y: number; n: number }>();
    for (const c of cells) {
      if (!c.place) continue;
      const a = acc.get(c.place) ?? { x: 0, y: 0, n: 0 };
      a.x += c.x; a.y += c.y; a.n++;
      acc.set(c.place, a);
    }
    const labels = [...acc.entries()].filter(([, a]) => a.n >= 12).map(([p, a]) => ({ p: prettyPlace(p), x: (a.x / a.n + 0.5) * CELL, y: (a.y / a.n + 0.5) * CELL }));
    return { bounds: [x0 * CELL, y0 * CELL, (x1 + 1) * CELL, (y1 + 1) * CELL], labels };
  }, [cells]);

  // Default view: around the throw, at least 1800 units across.
  let [bx0, by0, bx1, by1] = map?.bounds ?? [0, 0, 1, 1];
  if (!whole && pts.length) {
    const xs = pts.map((p) => p[0]), ys = pts.map((p) => p[1]);
    const cx = (Math.min(...xs) + Math.max(...xs)) / 2, cy = (Math.min(...ys) + Math.max(...ys)) / 2;
    const half = Math.max(900, (Math.max(...xs) - Math.min(...xs)) / 2 + 350, (Math.max(...ys) - Math.min(...ys)) / 2 + 350);
    [bx0, by0, bx1, by1] = [cx - half, cy - half, cx + half, cy + half];
  }
  const w = bx1 - bx0, h = by1 - by0;
  const vb = `${bx0} ${-by1} ${w} ${h}`;
  const u = w / 400; // one screen pixel at 400px width
  const refZ = stand?.[2] ?? land?.[2];
  const line = (ps: P3[]) => ps.map((p) => `${p[0]},${-p[1]}`).join(" ");

  return (
    <div className="minimap">
      <svg viewBox={vb} preserveAspectRatio="xMidYMid meet" role="img" aria-label="Overhead map of the throw">
        <rect x={bx0} y={-by1} width={w} height={h} fill="#0e0e10" />
        {cells.map((c, i) => {
          // Floors near the throw height are brighter than floors above or below it.
          const near = refZ == null || Math.abs(c.z - refZ) < 140;
          // Drawn a bit larger than the cell so sparse samples join into floor.
          return <rect key={i} x={c.x * CELL - 12} y={-(c.y + 1) * CELL - 12} width={CELL + 24} height={CELL + 24} fill={near ? "#3a3a42" : "#24242a"} />;
        })}
        {map?.labels.map((l) => (
          <text key={l.p} x={l.x} y={-l.y} fontSize={11 * u} fill="#8a8a94" textAnchor="middle" style={{ pointerEvents: "none" }}>{l.p}</text>
        ))}
        {others.map((o, i) => <polyline key={i} points={line(o)} fill="none" stroke="#ff9a4d" strokeOpacity={0.25} strokeWidth={1.5 * u} />)}
        {path && path.length > 1 ? (
          <polyline points={line(path)} fill="none" stroke="#ff9a4d" strokeWidth={2.5 * u} strokeLinejoin="round" />
        ) : stand && land ? (
          <line x1={stand[0]} y1={-stand[1]} x2={land[0]} y2={-land[1]} stroke="#ff9a4d" strokeWidth={2 * u} strokeDasharray={`${6 * u} ${5 * u}`} />
        ) : null}
        {land && <circle cx={land[0]} cy={-land[1]} r={144} fill="rgba(200,200,210,0.18)" stroke="#d8d8de" strokeWidth={1.5 * u} />}
        {stand && <circle cx={stand[0]} cy={-stand[1]} r={6 * u} fill="#3ecf8e" stroke="#0b0b0c" strokeWidth={1.5 * u} />}
      </svg>
      <div className="minimap-legend">
        <span><i style={{ background: "#3ecf8e" }} /> Stand here</span>
        <span><i style={{ background: "#ff9a4d" }} /> {path && path.length > 1 ? "Grenade path (from the demo)" : "Straight line, no path recorded"}</span>
        <span><i style={{ background: "#d8d8de", borderRadius: "50%" }} /> Lands (smoke size)</span>
        {cells.length > 0 && <button className="btn small ghost" onClick={() => setWhole(!whole)}>{whole ? "Zoom to throw" : "Whole map"}</button>}
      </div>
      {!cells.length && <p className="faint" style={{ margin: "6px 0 0" }}>No map outline yet. It is drawn from player positions once a demo of this map is imported.</p>}
    </div>
  );
}
