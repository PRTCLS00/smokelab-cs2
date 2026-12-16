import { useCallback, useEffect, useMemo, useState } from "react";
import { Link, useNavigate, useParams, useSearchParams } from "react-router-dom";
import { Lightbox } from "../components/Lightbox";
import { Empty, ErrorLine, SideToggle, SpawnDiagram, StatusBadge, useAsync } from "../components/ui";
import { api, inDesktop, mediaSrc } from "../lib/api";
import { GRENADES, TECHNIQUES, difficultyLabel, groupBySpawn, label, proUsage } from "../lib/labels";
import { tileStyle } from "../lib/mapStyle";
import type { LineupSummary, Side } from "../lib/types";

/**
 * The freeze-time screen: every spawn of the map/side at once, each with its
 * instant lineups. Never tracks or asks for the player's position.
 */
export default function InstantSmokes() {
  const { mapId } = useParams();
  const [params, setParams] = useSearchParams();
  const side: Side = params.get("side") === "CT" ? "CT" : "T";
  const nav = useNavigate();
  const maps = useAsync(() => api.listMaps(), []);
  const grid = useAsync(() => (mapId ? api.instantGrid(mapId, side) : Promise.resolve(undefined)), [mapId, side]);
  const [dest, setDest] = useState<number | null>(null);
  const [open, setOpen] = useState<number | null>(null);

  // Default to the remembered destination for this map.
  useEffect(() => {
    if (grid.data) setDest(grid.data.preferredDestinationId ?? null);
  }, [grid.data]);

  const chooseDest = useCallback(
    (id: number | null) => {
      setDest(id);
      if (mapId) api.setPreferredDestination(mapId, id).catch(() => {});
    },
    [mapId],
  );

  const bySpawn = useMemo(() => groupBySpawn(grid.data?.lineups ?? []), [grid.data]);

  if (!mapId) {
    return (
      <div className="page">
        <div className="page-head"><div><h1>Instant Smokes</h1><p>Pick a map. During a match, SmokeLab opens the right map automatically at T-side freeze time (Settings → Game State Integration) or with your hotkey.</p></div></div>
        <ErrorLine error={maps.error} />
        <div className="grid cols-4">
          {maps.data?.map((m) => (
            <Link key={m.id} to={`/instant/${m.id}?side=T`} className="map-tile" style={tileStyle(m.id)}>
              <span className="name">{m.name}</span>
              <span className="meta"><span>{m.spawnCount} spawns recorded</span></span>
            </Link>
          ))}
        </div>
      </div>
    );
  }

  const g = grid.data;
  const mapName = maps.data?.find((m) => m.id === mapId)?.name ?? mapId;
  const visible = (ls: LineupSummary[]) => (dest == null ? ls : ls.filter((l) => l.destinationId === dest));
  const destName = g?.destinations.find((d) => d.id === dest)?.name;

  return (
    <div className="page" style={{ maxWidth: "none" }}>
      <div className="page-head" style={{ marginBottom: 14 }}>
        <div className="row" style={{ gap: 14 }}>
          <h1 style={{ fontSize: 30 }}>{mapName}</h1>
          <SideToggle value={side} onChange={(s) => setParams({ side: s })} />
        </div>
        <div className="row">
          <select value={mapId} onChange={(e) => nav(`/instant/${e.target.value}?side=${side}`)}>
            {maps.data?.map((m) => <option key={m.id} value={m.id}>{m.name}</option>)}
          </select>
          <Link className="btn" to={`/maps/${mapId}`}>Manage spawns</Link>
          {inDesktop() && <button className="btn ghost" onClick={() => api.hideWindow()}>Hide</button>}
        </div>
      </div>

      <ErrorLine error={grid.error} />

      {g && g.destinations.length > 0 && (
        <div className="chips" style={{ marginBottom: 16 }}>
          <button className={`chip ${dest == null ? "on" : ""}`} onClick={() => chooseDest(null)}>All destinations</button>
          {g.destinations.map((d) => (
            <button key={d.id} className={`chip ${dest === d.id ? "on" : ""}`} onClick={() => chooseDest(d.id)}>
              {d.name}{d.area ? ` · ${d.area}` : ""}
            </button>
          ))}
        </div>
      )}

      {g && g.spawns.length === 0 && (
        <Empty title={`No ${side} spawn positions recorded for ${mapName}`}>
          Spawns are added from parsed pro demos or by you in <Link to={`/maps/${mapId}`} style={{ color: "var(--accent-2)" }}>the map page</Link>.
          Once spawns exist, every one of them shows here at once, with its verified instant smokes, and spawns with no verified instant smoke are flagged.
        </Empty>
      )}

      <div className="instant-wrap">
        {g?.spawns.map((s) => {
          const all = bySpawn.get(s.id) ?? [];
          const ls = visible(all);
          const hasVerified = ls.some((l) => l.status === "verified" && l.grenade === "smoke");
          return (
            <div key={s.id} className={`spawn-col ${ls.length === 0 ? "empty" : ""}`}>
              <div className="spawn-head">
                <div className="spawn-num">{s.spawnNumber}</div>
                <div style={{ flex: 1, minWidth: 0 }}>
                  <div className="sp-label">{s.label ?? `${side} spawn ${s.spawnNumber}`}</div>
                  {!hasVerified && <div style={{ color: "var(--bad)", fontSize: 12, fontWeight: 600 }}>No verified instant smoke{destName ? ` to ${destName}` : ""}</div>}
                </div>
                <SpawnDiagram spawns={g.spawns} current={s.id} />
              </div>
              {ls.length === 0 && <div className="no-instant">Nothing recorded from this spawn{destName ? ` for ${destName}` : ""}.</div>}
              {ls.map((l) => (
                <div key={l.id} className="ilineup" onClick={() => setOpen(l.id)}>
                  <div className="aim">{l.aimImage ? <img src={mediaSrc(l.aimImage)} alt="" /> : "No aiming screenshot yet"}</div>
                  <div className="info">
                    <div className="row" style={{ justifyContent: "space-between" }}>
                      <span className="dest">{l.grenade !== "smoke" && <span style={{ color: "var(--text-2)" }}>{label(GRENADES, l.grenade)} · </span>}{l.destinationName ?? l.title}</span>
                      <StatusBadge status={l.status} />
                    </div>
                    <span className="tech">{label(TECHNIQUES, l.throwTechnique) || "Technique not set"}</span>
                    {l.movement && <span className="move">{l.movement}</span>}
                    <span className="move faint">{difficultyLabel(l.difficulty)} · {proUsage(l.proObservationCount, l.lastProObservation)}</span>
                  </div>
                </div>
              ))}
            </div>
          );
        })}
      </div>
      {open != null && <Lightbox id={open} onClose={() => setOpen(null)} />}
    </div>
  );
}
