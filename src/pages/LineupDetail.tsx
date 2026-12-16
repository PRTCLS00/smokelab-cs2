import { useEffect, useState } from "react";
import { Link, useNavigate, useParams } from "react-router-dom";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { LineupGrid } from "../components/LineupCard";
import { Magnified, parseCrop } from "../components/Magnifier";
import { MiniMap, parseSetpos } from "../components/MiniMap";
import { ConfirmButton, CopyCmd as Copy, ErrorLine, PageHead, SideBadge, StatusBadge, Toast, useAsync } from "../components/ui";
import { api, mediaSrc } from "../lib/api";
import { CATEGORIES, GIVE_GRENADE, GRENADES, LEVELS, MEDIA_KINDS, PRACTICE_CFG, STATUS_INFO, TECHNIQUES, difficultyLabel, label, prettyPlace, proUsage } from "../lib/labels";
import type { LearningMode, Media, Status } from "../lib/types";

const SLOTS = ["standing", "aim", "aim_zoom", "landing", "coverage_t", "coverage_ct"];

export default function LineupDetail() {
  const id = Number(useParams().id);
  const nav = useNavigate();
  const { data: d, error, reload } = useAsync(() => api.getLineup(id), [id]);
  const settings = useAsync(() => api.getSettings(), []);
  const mapId = d?.summary.mapId;
  const outline = useAsync(() => (mapId ? api.mapOutline(mapId) : Promise.resolve([])), [mapId]);
  const [mode, setMode] = useState<LearningMode>("reference");
  const [revealed, setRevealed] = useState(false);
  const [note, setNote] = useState("");
  const [toast, setToast] = useState<string | null>(null);
  const [err, setErr] = useState<unknown>();
  const [pickCrop, setPickCrop] = useState(false);

  useEffect(() => { if (settings.data) setMode(settings.data.learningMode); }, [settings.data]);
  useEffect(() => { setNote(d?.note ?? ""); setRevealed(false); }, [d]);

  if (error) return <div className="page"><ErrorLine error={error} /></div>;
  if (!d) return <div className="page" />;
  const s = d.summary;
  const hideRefs = mode !== "reference" && !revealed;
  const byKind = (k: string) => d.media.filter((m) => m.kind === k);
  const aim = byKind("aim")[0];
  const crop = parseCrop(aim?.crop);

  const act = async (fn: () => Promise<unknown>, msg?: string) => {
    setErr(undefined);
    try { await fn(); if (msg) setToast(msg); reload(); } catch (e) { setErr(e); }
  };

  const attach = async (kind: string) => {
    const video = kind === "video";
    const file = await openDialog({
      multiple: false,
      filters: [video ? { name: "Video", extensions: ["mp4", "webm"] } : { name: "CS2 screenshot", extensions: ["png", "jpg", "jpeg", "webp"] }],
    });
    if (typeof file === "string") act(() => api.addMedia(id, kind, file), "Media attached");
  };

  const slot = (k: string) => {
    const items: Media[] = byKind(k);
    const m = items[0];
    const isAimRef = k === "aim" || k === "aim_zoom";
    const zoomFromAim = k === "aim_zoom" && !m && aim && crop;
    return (
      <div key={k} className={`media-slot ${m || zoomFromAim ? "" : "missing"}`}>
        <div className="ms-img" onClick={(e) => {
          if (k === "aim" && pickCrop && m) {
            const r = (e.currentTarget as HTMLDivElement).getBoundingClientRect();
            const c = { cx: (e.clientX - r.left) / r.width, cy: (e.clientY - r.top) / r.height, zoom: 4 };
            setPickCrop(false);
            act(() => api.setMediaCrop(m.id, JSON.stringify(c)), "Magnified reference set");
          }
        }} style={k === "aim" && pickCrop ? { cursor: "crosshair" } : undefined}>
          {m ? <img src={mediaSrc(m.path)} alt="" /> : zoomFromAim ? <Magnified path={aim.path} crop={crop!} /> : <span>Not captured yet</span>}
          {isAimRef && hideRefs && (m || zoomFromAim) && <div className="hidden-ref" onClick={(e) => { e.stopPropagation(); setRevealed(true); }}>Memory mode: click to reveal</div>}
        </div>
        <div className="ms-cap">
          <span>{label(MEDIA_KINDS, k)}{m?.width ? ` · ${m.width}×${m.height}` : ""}{m?.attribution ? ` · ${m.attribution}` : ""}</span>
          <span className="row" style={{ gap: 4 }}>
            {k === "aim" && m && <button className="btn small ghost" onClick={() => setPickCrop(!pickCrop)}>{pickCrop ? "Click the image…" : "Set zoom point"}</button>}
            {m ? <button className="btn small ghost danger" onClick={() => act(() => api.removeMedia(m.id))}>Remove</button>
              : <button className="btn small" onClick={() => attach(k)}>Attach</button>}
          </span>
        </div>
      </div>
    );
  };
  const video = byKind("video")[0];

  // Where to stand, where it lands and the recorded path.
  const obsPath = d.observations.find((o) => (o.trajectory?.length ?? 0) > 1);
  const firstObs = obsPath ?? d.observations[0];
  const stand = parseSetpos(d.setpos) ?? (firstObs?.throwX != null ? [firstObs.throwX, firstObs.throwY!, firstObs.throwZ!] as [number, number, number] : null);
  const landObs = d.observations.find((o) => o.landX != null);
  const land = landObs ? [landObs.landX!, landObs.landY!, landObs.landZ!] as [number, number, number] : null;
  const elevation = d.observations.find((o) => o.landElevation != null)?.landElevation;
  const flight = d.observations.find((o) => o.flightMs != null)?.flightMs;
  const cmd = [d.setpos, d.setang].filter(Boolean).join(";");

  return (
    <div className="page">
      <PageHead title={s.title} sub={<span className="row" style={{ gap: 6 }}>
        <StatusBadge status={s.status} /><SideBadge side={s.side} />
        <span className="badge plain">{label(GRENADES, s.grenade)}</span>
        <Link to={`/maps/${s.mapId}`} className="badge plain">{s.mapId}</Link>
        {s.categories.map((c) => <span key={c} className="badge plain">{label(CATEGORIES, c)}</span>)}
      </span>}>
        <div className="seg">
          {(["reference", "memory"] as LearningMode[]).map((m) => (
            <button key={m} className={mode === m ? "on" : ""} onClick={() => { setMode(m); setRevealed(false); }}>{m === "reference" ? "Reference" : "Memory"}</button>
          ))}
        </div>
        <button className="btn" onClick={() => act(() => api.setFavorite(id, !s.favorite))}>{s.favorite ? "★ Favorited" : "☆ Favorite"}</button>
        <Link className="btn" to={`/edit/${id}`}>Edit</Link>
      </PageHead>
      <ErrorLine error={err} />

      <div className="detail">
        <div className="grid" style={{ gap: 18 }}>
          {(stand || land) && (
            <div className="panel where">
              <MiniMap cells={outline.data ?? []} stand={stand} land={land} path={obsPath?.trajectory}
                others={d.observations.filter((o) => o !== obsPath && (o.trajectory?.length ?? 0) > 1).slice(0, 8).map((o) => o.trajectory!)} />
              <div className="where-info">
                <h2 style={{ marginTop: 0 }}>Where to stand and how to throw</h2>
                {cmd ? (
                  <>
                    <div className="faint">Position and aim (console, <code>sv_cheats 1</code>):</div>
                    <Copy text={cmd} />
                  </>
                ) : <p className="faint">No position recorded yet.</p>}
                <div className="where-tech">{label(TECHNIQUES, s.throwTechnique) || "Technique not clear from the demo, try left click first"}</div>
                {s.movement && <p className="muted" style={{ margin: "4px 0 0" }}>{s.movement}</p>}
                <dl className="kv" style={{ marginTop: 12 }}>
                  {s.spawnNumber && (<><dt>Spawn</dt><dd>{s.side} spawn {s.spawnNumber}</dd></>)}
                  {firstObs?.throwPlace && (<><dt>From</dt><dd>{prettyPlace(firstObs.throwPlace)}</dd></>)}
                  {s.destinationName && (<><dt>Lands</dt><dd>{s.destinationName}</dd></>)}
                  {elevation != null && (<><dt>Landing height</dt><dd>{elevation >= 48 ? <b style={{ color: "var(--warn)" }}>{Math.round(elevation)} u above the floor (sits on a ledge or door frame)</b> : "On the ground"}</dd></>)}
                  {flight != null && (<><dt>Flight</dt><dd>{(flight / 1000).toFixed(1)} s</dd></>)}
                </dl>
              </div>
            </div>
          )}
          {(d.setpos || d.setang) && s.status === "observed" && (
            <div className="panel recreate">
              <h2>Recreate it from the pro demo</h2>
              <p className="faint" style={{ marginTop: 0 }}>Position and aim come straight from the demo. Small differences are normal, so check where it lands before you trust it.</p>
              <ol>
                <li>Start a private match on this map (Play → Practice, or <code>map de_{s.mapId}</code> in the console), then paste:<Copy text={PRACTICE_CFG} /></li>
                <li>Get the grenade:<Copy text={GIVE_GRENADE[s.grenade] ?? "give weapon_smokegrenade"} /></li>
                <li>Teleport to the pro's spot and aim:<Copy text={[d.setpos, d.setang].filter(Boolean).join(";")} /></li>
                <li>Throw it: <b>{label(TECHNIQUES, s.throwTechnique) || "technique not clear from the demo, try left click first"}</b>. {s.movement}</li>
                <li>If it lands right, take your screenshots (standing spot, aim, landing) and add them below, then press <b>I verified it in-game</b>. If it doesn't, set the status to Outdated or fix the angles in the editor.</li>
              </ol>
            </div>
          )}
          <div className="media-grid">{SLOTS.map(slot)}</div>
          <div className="panel">
            <h2>Video demonstration</h2>
            {video ? <video src={mediaSrc(video.path)} controls style={{ width: "100%", borderRadius: 8 }} /> : <p className="faint">No video attached. <button className="btn small" onClick={() => attach("video")}>Attach video</button></p>}
          </div>
          <div className="panel">
            <h2>How to throw</h2>
            <dl className="kv">
              <dt>Throw technique</dt><dd style={{ color: "var(--accent-2)", fontWeight: 650 }}>{label(TECHNIQUES, s.throwTechnique) || "Not set"}</dd>
              <dt>Movement</dt><dd>{s.movement || <span className="faint">—</span>}</dd>
              <dt>Timing</dt><dd>{d.timing || <span className="faint">—</span>}</dd>
              <dt>Deployment time</dt><dd>{d.deploymentTimeMs ? `${(d.deploymentTimeMs / 1000).toFixed(1)} s (measured)` : <span className="faint">Not measured</span>}</dd>
              <dt>Difficulty</dt><dd>{difficultyLabel(s.difficulty)}</dd>
              {s.spawnNumber && (<><dt>Spawn</dt><dd>{s.side} spawn {s.spawnNumber}{d.spawn?.label ? ` (${d.spawn.label})` : ""}</dd></>)}
            </dl>
            {(d.setpos || d.setang) && s.status !== "observed" && (
              <div style={{ marginTop: 14 }}>
                <h3>Practice server position</h3>
                <p className="faint" style={{ marginTop: 0 }}>Paste into the console on a private server with <code>sv_cheats 1</code>.</p>
                <Copy text={[d.setpos, d.setang].filter(Boolean).join(";")} />
              </div>
            )}
          </div>
          <div className="grid cols-2">
            <div className="panel"><h2>Tactical purpose</h2><p className="muted" style={{ whiteSpace: "pre-wrap" }}>{d.tacticalPurpose || "—"}</p></div>
            <div className="panel"><h2>Common mistakes</h2><p className="muted" style={{ whiteSpace: "pre-wrap" }}>{d.commonMistakes || "—"}</p></div>
          </div>
          <div className="panel"><h2>Smoke quality</h2><p className="muted" style={{ whiteSpace: "pre-wrap" }}>{d.qualityNotes || "Landing height, gaps, one-way visibility and depth not described yet."}</p></div>
          <div className="panel">
            <h2>Professional references</h2>
            <p className="muted" style={{ marginTop: -4 }}>{proUsage(s.proObservationCount, s.lastProObservation)}. Only throws found in parsed demos are listed.</p>
            {d.observations.length > 0 && (
              <table className="t">
                <thead><tr><th>Player</th><th>Team</th><th>vs</th><th>Tournament</th><th>Date</th><th className="num">Round</th><th>How (from demo)</th><th className="num">Flight</th><th>Source</th></tr></thead>
                <tbody>
                  {d.observations.map((o, i) => (
                    <tr key={o.id ?? i}><td>{o.player}</td><td>{o.team ?? "—"}</td><td>{o.opponent ?? "—"}</td><td>{o.tournament ?? "—"}</td><td>{o.matchDate ?? "—"}</td><td className="num">{o.roundNumber ?? "—"}</td>
                      <td title={o.throwPlace ? `From ${prettyPlace(o.throwPlace)} to ${prettyPlace(o.landPlace) || "?"}` : undefined}>
                        {label(TECHNIQUES, o.technique) || "—"}
                        {o.secsAfterFreeze != null && o.secsAfterFreeze < 20 ? <span className="faint"> · {o.secsAfterFreeze.toFixed(1)} s into the round</span> : null}
                      </td>
                      <td className="num">{o.flightMs != null ? `${(o.flightMs / 1000).toFixed(1)} s` : "—"}</td>
                      <td>{o.sourceUrl ? <a href={o.sourceUrl} target="_blank" rel="noreferrer" style={{ color: "var(--accent-2)" }}>link</a> : o.demoFile ?? "—"}</td></tr>
                  ))}
                </tbody>
              </table>
            )}
            {d.sources.length > 0 && (
              <>
                <h3 style={{ marginTop: 14 }}>Sources</h3>
                <ul className="muted" style={{ margin: 0, paddingLeft: 18 }}>
                  {d.sources.map((src, i) => <li key={i}>{src.title ?? src.kind}{src.author ? ` · ${src.author}` : ""}{src.url ? <> · <a href={src.url} target="_blank" rel="noreferrer" style={{ color: "var(--accent-2)" }}>{src.url}</a></> : ""}</li>)}
                </ul>
              </>
            )}
          </div>
          {d.variations.length > 0 && (
            <div>
              <h2>Alternative variations</h2>
              {d.variantNotes && <p className="muted">{d.variantNotes}</p>}
              <LineupGrid lineups={d.variations} />
            </div>
          )}
        </div>

        <div className="grid" style={{ gap: 14, position: "sticky", top: 16 }}>
          <div className="panel">
            <h2>Trust</h2>
            <p className="muted" style={{ marginTop: -4 }}>{STATUS_INFO[s.status].hint}</p>
            <dl className="kv">
              <dt>Last verified</dt><dd>{d.verifiedAt ? `${d.verifiedAt.slice(0, 10)} (${d.verifiedBy})` : "Never"}</dd>
              <dt>Map version</dt><dd>{d.mapVersion ?? "Not tracked"}</dd>
              <dt>Origin</dt><dd>{s.origin === "pro_demo" ? "Pro demo" : s.origin === "pack" ? "Lineup pack" : "You"}</dd>
            </dl>
            <div className="row" style={{ marginTop: 12 }}>
              <select value={s.status} onChange={(e) => act(() => api.setLineupStatus(id, e.target.value as Status), "Status updated")}>
                {(Object.keys(STATUS_INFO) as Status[]).map((k) => <option key={k} value={k}>{STATUS_INFO[k].label}</option>)}
              </select>
              {s.status !== "verified" && <button className="btn primary" onClick={() => act(() => api.setLineupStatus(id, "verified"), "Marked verified today")}>I verified it in-game</button>}
            </div>
          </div>
          <div className="panel">
            <h2>Practice</h2>
            <dl className="kv">
              <dt>Level</dt><dd>{label(LEVELS, d.progress.level)}</dd>
              <dt>Attempts</dt><dd>{d.progress.successCount} ✓ · {d.progress.failCount} ✗</dd>
              <dt>Next review</dt><dd>{d.progress.dueAt ? new Date(d.progress.dueAt).toLocaleString() : "—"}</dd>
            </dl>
            <div className="row" style={{ marginTop: 12 }}>
              <button className="btn" style={{ color: "var(--ok)" }} onClick={() => act(() => api.recordAttempt(id, true, mode), "Success recorded")}>Landed it</button>
              <button className="btn" style={{ color: "var(--bad)" }} onClick={() => act(() => api.recordAttempt(id, false, mode), "Miss recorded")}>Missed</button>
              <select value={d.progress.level} onChange={(e) => act(() => api.setLevel(id, e.target.value as never))}>
                {LEVELS.map((l) => <option key={l.id} value={l.id}>{l.label}</option>)}
              </select>
            </div>
          </div>
          <div className="panel">
            <h2>Personal notes</h2>
            <textarea value={note} onChange={(e) => setNote(e.target.value)} placeholder="Your own reminders…" />
            <div className="row" style={{ marginTop: 8 }}>
              <button className="btn small" disabled={note === (d.note ?? "")} onClick={() => act(() => api.setNote(id, note), "Note saved")}>Save note</button>
            </div>
          </div>
          <ConfirmButton onConfirm={() => api.deleteLineup(id).then(() => nav(-1)).catch(setErr)}>Delete lineup</ConfirmButton>
        </div>
      </div>
      <Toast msg={toast} onDone={() => setToast(null)} />
    </div>
  );
}
