import { useState } from "react";
import { Link } from "react-router-dom";
import { LineupGrid } from "../components/LineupCard";
import { Empty, ErrorLine, PageHead, StatusBadge, useAsync } from "../components/ui";
import { api, mediaSrc } from "../lib/api";
import { TECHNIQUES, label } from "../lib/labels";
import type { LineupSummary } from "../lib/types";

function Exam({ onDone }: { onDone: () => void }) {
  const maps = useAsync(() => api.listMaps(), []);
  const [mapId, setMapId] = useState<string>("");
  const [cur, setCur] = useState<LineupSummary | null | undefined>(undefined);
  const [revealed, setRevealed] = useState(false);
  const [err, setErr] = useState<unknown>();
  const next = async () => {
    setRevealed(false);
    try { setCur(await api.examPick(mapId || undefined, cur?.id)); } catch (e) { setErr(e); }
  };
  const grade = async (ok: boolean) => {
    if (!cur) return;
    try { await api.recordAttempt(cur.id, ok, "exam"); onDone(); next(); } catch (e) { setErr(e); }
  };
  return (
    <div className="panel">
      <h2>Exam mode</h2>
      <p className="muted" style={{ marginTop: -4 }}>SmokeLab picks a lineup (due and unmastered first). Throw it in-game from memory, then reveal the reference and grade yourself.</p>
      <ErrorLine error={err} />
      <div className="row">
        <select value={mapId} onChange={(e) => setMapId(e.target.value)}>
          <option value="">All maps</option>
          {maps.data?.map((m) => <option key={m.id} value={m.id}>{m.name}</option>)}
        </select>
        <button className="btn primary" onClick={next}>{cur ? "Skip" : "Start exam"}</button>
      </div>
      {cur === null && <p className="faint" style={{ marginTop: 12 }}>No verified or recreated lineups to test on this selection yet.</p>}
      {cur && (
        <div style={{ marginTop: 16 }} className="grid cols-2">
          <div>
            <div style={{ fontSize: 13, color: "var(--text-3)" }}>{cur.mapId} · {cur.side} side{cur.spawnNumber ? ` · spawn ${cur.spawnNumber}` : ""}</div>
            <div style={{ fontSize: 24, fontWeight: 750, margin: "4px 0 8px" }}>{cur.destinationName ?? cur.title}</div>
            <StatusBadge status={cur.status} />
            {revealed && (
              <div style={{ marginTop: 12 }}>
                <div style={{ color: "var(--accent-2)", fontWeight: 650 }}>{label(TECHNIQUES, cur.throwTechnique) || "Technique not set"}</div>
                <div className="muted">{cur.movement}</div>
                <Link to={`/lineup/${cur.id}`} className="faint">Open full lineup</Link>
              </div>
            )}
            <div className="row" style={{ marginTop: 16 }}>
              {!revealed ? <button className="btn" onClick={() => setRevealed(true)}>Reveal reference</button> : (
                <>
                  <button className="btn" style={{ color: "var(--ok)" }} onClick={() => grade(true)}>I landed it</button>
                  <button className="btn" style={{ color: "var(--bad)" }} onClick={() => grade(false)}>I missed</button>
                </>
              )}
            </div>
          </div>
          <div className="media-slot">
            <div className="ms-img">
              {revealed && cur.aimImage ? <img src={mediaSrc(cur.aimImage)} alt="" /> : <span>{revealed ? "No aiming screenshot" : "Hidden until you reveal"}</span>}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

export default function Training() {
  const ov = useAsync(() => api.trainingOverview(), []);
  const o = ov.data;
  return (
    <div className="page">
      <PageHead title="Training" sub="Four levels (Unlearned, Learning, Practicing, Mastered) driven by spaced repetition of your real in-game attempts." />
      <ErrorLine error={ov.error} />
      <div className="grid cols-2" style={{ marginBottom: 18 }}>
        <div className="panel">
          <h2>Map mastery</h2>
          <table className="t">
            <thead><tr><th>Map</th><th className="num">Lineups</th><th className="num">Learning</th><th className="num">Practicing</th><th className="num">Mastered</th><th style={{ width: 140 }}>Mastery</th></tr></thead>
            <tbody>
              {o?.maps.map((m) => (
                <tr key={m.mapId}>
                  <td>{m.name}</td><td className="num">{m.total}</td><td className="num">{m.learning}</td><td className="num">{m.practicing}</td><td className="num">{m.mastered}</td>
                  <td><div className="row" style={{ gap: 8 }}><div className="bar" style={{ flex: 1 }}><i style={{ width: `${m.masteryPercent}%` }} /></div><span className="faint">{m.total ? `${Math.round(m.masteryPercent)}%` : "—"}</span></div></td>
                </tr>
              ))}
            </tbody>
          </table>
          <p className="faint" style={{ marginBottom: 0 }}>
            {o?.totalAttempts ? `${o.totalAttempts} attempts logged · ${Math.round((o.successRate ?? 0) * 100)}% success` : "No attempts logged yet."}
            {" "}Memory mode (hide aim references until revealed) is on every lineup page.
          </p>
        </div>
        <Exam onDone={ov.reload} />
      </div>
      <h2>Due for review</h2>
      {o && o.due.length === 0 ? <Empty title="Nothing due right now" /> : o && <LineupGrid lineups={o.due} />}
      <h2 style={{ marginTop: 24 }}>Recently practiced</h2>
      {o && o.recent.length === 0 ? <Empty title="No practice yet">Use “Landed it / Missed” on a lineup page, or Exam mode above.</Empty> : o && <LineupGrid lineups={o.recent} />}
    </div>
  );
}
