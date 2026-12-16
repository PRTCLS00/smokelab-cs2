import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { api, mediaSrc } from "../lib/api";
import { TECHNIQUES, difficultyLabel, label, proUsage } from "../lib/labels";
import type { LineupDetail } from "../lib/types";
import { StatusBadge } from "./ui";

/** Full-screen enlarged view of one lineup, optimised for a glance during freeze time. */
export function Lightbox({ id, onClose }: { id: number; onClose: () => void }) {
  const [d, setD] = useState<LineupDetail>();
  const [kind, setKind] = useState("aim");
  useEffect(() => {
    api.getLineup(id).then(setD).catch(() => {});
  }, [id]);
  useEffect(() => {
    const k = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("keydown", k);
    return () => window.removeEventListener("keydown", k);
  }, [onClose]);
  if (!d) return <div className="lightbox" onClick={onClose} />;
  const kinds = ["standing", "aim", "aim_zoom", "landing"].filter((k) => d.media.some((m) => m.kind === k));
  const media = d.media.find((m) => m.kind === kind) ?? d.media.find((m) => m.kind !== "video");
  const s = d.summary;
  return (
    <div className="lightbox" onClick={onClose}>
      <div className="lb-head" onClick={(e) => e.stopPropagation()}>
        <h2 style={{ margin: 0, fontSize: 22 }}>{s.destinationName ?? s.title}</h2>
        {s.spawnNumber && <span className="badge plain">Spawn {s.spawnNumber}</span>}
        <StatusBadge status={s.status} />
        <div className="spacer" />
        <div className="seg">
          {kinds.map((k) => (
            <button key={k} className={k === (media?.kind ?? "") ? "on" : ""} onClick={() => setKind(k)}>
              {k === "aim_zoom" ? "Zoom" : k[0].toUpperCase() + k.slice(1)}
            </button>
          ))}
        </div>
        <Link className="btn" to={`/lineup/${s.id}`}>Full page</Link>
        <button className="btn" onClick={onClose}>Close (Esc)</button>
      </div>
      <div className="lb-body" onClick={(e) => e.stopPropagation()}>
        <div className="lb-img">
          {media ? <img src={mediaSrc(media.path)} alt="" /> : <span className="faint">No screenshot captured for this lineup yet.</span>}
        </div>
        <div className="lb-side panel">
          <div style={{ fontSize: 20, fontWeight: 750, color: "var(--accent-2)" }}>{label(TECHNIQUES, s.throwTechnique) || "Technique not set"}</div>
          <p style={{ fontSize: 15, lineHeight: 1.5 }}>{s.movement || <span className="faint">No movement notes.</span>}</p>
          {d.timing && <p className="muted">{d.timing}</p>}
          <dl className="kv">
            <dt>Difficulty</dt><dd>{difficultyLabel(s.difficulty)}</dd>
            <dt>Pro usage</dt><dd>{proUsage(s.proObservationCount, s.lastProObservation)}</dd>
            {d.qualityNotes && (<><dt>Smoke quality</dt><dd>{d.qualityNotes}</dd></>)}
          </dl>
        </div>
      </div>
    </div>
  );
}
