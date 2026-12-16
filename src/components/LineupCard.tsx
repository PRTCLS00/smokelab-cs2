import { useNavigate } from "react-router-dom";
import { mediaSrc } from "../lib/api";
import { GRENADES, TECHNIQUES, difficultyLabel, label, proUsage } from "../lib/labels";
import type { LineupSummary } from "../lib/types";
import { SideBadge, StatusBadge } from "./ui";

export function LineupCard({ l }: { l: LineupSummary }) {
  const nav = useNavigate();
  const img = mediaSrc(l.aimImage);
  return (
    <div className="lcard" onClick={() => nav(`/lineup/${l.id}`)}>
      <div className="thumb">
        {img ? <img src={img} alt="" loading="lazy" /> : <div className="nothumb">No aiming screenshot yet</div>}
      </div>
      <div className="body">
        <div className="title">{l.title}</div>
        <div className="meta">
          <StatusBadge status={l.status} />
          <SideBadge side={l.side} />
          <span className="badge plain">{label(GRENADES, l.grenade)}</span>
          {l.isInstant && <span className="badge plain">Instant{l.spawnNumber ? ` · spawn ${l.spawnNumber}` : ""}</span>}
          {l.favorite && <span className="badge pro">★</span>}
        </div>
        <div className="line">
          {l.destinationName ?? "No destination"}
          {l.area ? ` · ${l.area}` : ""}
        </div>
        <div className="line">
          {label(TECHNIQUES, l.throwTechnique) || "Technique not set"} · {difficultyLabel(l.difficulty)}
        </div>
        <div className="line faint">{proUsage(l.proObservationCount, l.lastProObservation)}</div>
      </div>
    </div>
  );
}

export function LineupGrid({ lineups }: { lineups: LineupSummary[] }) {
  return (
    <div className="lineup-grid">
      {lineups.map((l) => (
        <LineupCard key={l.id} l={l} />
      ))}
    </div>
  );
}
