import { useEffect, useState, type ReactNode } from "react";
import { STATUS_INFO } from "../lib/labels";
import type { Side, Spawn, Status } from "../lib/types";

export function PageHead({ title, sub, children }: { title: string; sub?: ReactNode; children?: ReactNode }) {
  return (
    <div className="page-head">
      <div>
        <h1>{title}</h1>
        {sub && <p>{sub}</p>}
      </div>
      {children && <div className="row">{children}</div>}
    </div>
  );
}

export function StatusBadge({ status }: { status: Status }) {
  const s = STATUS_INFO[status];
  return (
    <span className={`badge ${status}`} title={s.hint}>
      {s.label}
    </span>
  );
}

export function SideBadge({ side }: { side: string }) {
  return <span className={`badge side-${side}`}>{side}</span>;
}

export function SideToggle({ value, onChange }: { value: Side; onChange: (s: Side) => void }) {
  return (
    <div className="seg">
      <button className={value === "T" ? "on t" : ""} onClick={() => onChange("T")}>T side</button>
      <button className={value === "CT" ? "on ct" : ""} onClick={() => onChange("CT")}>CT side</button>
    </div>
  );
}

export function Empty({ title, children }: { title: string; children?: ReactNode }) {
  return (
    <div className="empty-state">
      <h3>{title}</h3>
      {children && <p>{children}</p>}
    </div>
  );
}

export function ErrorLine({ error }: { error: unknown }) {
  if (!error) return null;
  return <div className="callout error">{String(error instanceof Error ? error.message : error)}</div>;
}

/** Load async data with loading/error state; `reload` re-runs it. */
export function useAsync<T>(fn: () => Promise<T>, deps: unknown[]): {
  data: T | undefined;
  error: unknown;
  loading: boolean;
  reload: () => void;
} {
  const [data, setData] = useState<T>();
  const [error, setError] = useState<unknown>();
  const [loading, setLoading] = useState(true);
  const [tick, setTick] = useState(0);
  useEffect(() => {
    let alive = true;
    setLoading(true);
    fn()
      .then((d) => alive && (setData(d), setError(undefined)))
      .catch((e) => alive && setError(e))
      .finally(() => alive && setLoading(false));
    return () => {
      alive = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [...deps, tick]);
  return { data, error, loading, reload: () => setTick((t) => t + 1) };
}

/**
 * Small spawn location diagram drawn from the real spawn coordinates of the
 * map/side (no invented layout). If coordinates are missing, it says so.
 */
export function SpawnDiagram({ spawns, current }: { spawns: Spawn[]; current: number }) {
  const pts = spawns.filter((s) => s.posX != null && s.posY != null);
  if (pts.length < 2 || !pts.some((s) => s.id === current)) {
    return (
      <svg className="spawn-diagram" viewBox="0 0 64 48" aria-label="No spawn coordinates recorded">
        <text x="32" y="28" fill="#6c6c76" fontSize="8" textAnchor="middle">no coords</text>
      </svg>
    );
  }
  const xs = pts.map((s) => s.posX!);
  const ys = pts.map((s) => s.posY!);
  const [minX, maxX, minY, maxY] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const sx = (x: number) => 8 + ((x - minX) / (maxX - minX || 1)) * 48;
  const sy = (y: number) => 40 - ((y - minY) / (maxY - minY || 1)) * 32; // world Y up
  return (
    <svg className="spawn-diagram" viewBox="0 0 64 48">
      {pts.map((s) => (
        <circle key={s.id} cx={sx(s.posX!)} cy={sy(s.posY!)} r={s.id === current ? 4.2 : 2.4}
          fill={s.id === current ? "#ff7a1a" : "#4a4a55"} />
      ))}
    </svg>
  );
}

export function Toast({ msg, onDone }: { msg: string | null; onDone: () => void }) {
  useEffect(() => {
    if (!msg) return;
    const t = setTimeout(onDone, 3500);
    return () => clearTimeout(t);
  }, [msg, onDone]);
  return msg ? <div className="toast">{msg}</div> : null;
}

/** Destructive action that needs a second click (no blocking browser dialogs). */
export function ConfirmButton({ children, onConfirm, className = "btn danger ghost" }: { children: ReactNode; onConfirm: () => void; className?: string }) {
  const [armed, setArmed] = useState(false);
  useEffect(() => {
    if (!armed) return;
    const t = setTimeout(() => setArmed(false), 3000);
    return () => clearTimeout(t);
  }, [armed]);
  return (
    <button className={className} onClick={() => (armed ? onConfirm() : setArmed(true))}>
      {armed ? "Click again to confirm" : children}
    </button>
  );
}

/** A console command with a copy button. */
export function CopyCmd({ text }: { text: string }) {
  const [ok, setOk] = useState(false);
  return (
    <div className="cmd">
      <code>{text}</code>
      <button className="btn small" onClick={() => navigator.clipboard.writeText(text).then(() => { setOk(true); setTimeout(() => setOk(false), 1200); })}>
        {ok ? "Copied" : "Copy"}
      </button>
    </div>
  );
}
