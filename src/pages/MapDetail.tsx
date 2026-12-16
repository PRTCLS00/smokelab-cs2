import { useState } from "react";
import { Link, useParams } from "react-router-dom";
import { LineupGrid } from "../components/LineupCard";
import { Empty, ErrorLine, PageHead, SideBadge, Toast, useAsync } from "../components/ui";
import { api } from "../lib/api";
import { poolLabel } from "../lib/labels";
import type { Side } from "../lib/types";

/** Map hub: spawns, destinations, version tracking and all lineups for the map. */
export default function MapDetail() {
  const { mapId = "" } = useParams();
  const maps = useAsync(() => api.listMaps(), []);
  const spawns = useAsync(() => api.listSpawns(mapId), [mapId]);
  const dests = useAsync(() => api.listDestinations(mapId), [mapId]);
  const lineups = useAsync(() => api.listLineups({ mapId }), [mapId]);
  const map = maps.data?.find((m) => m.id === mapId);
  const [toast, setToast] = useState<string | null>(null);
  const [err, setErr] = useState<unknown>();

  const [sp, setSp] = useState({ side: "T" as Side, number: "", label: "", setpos: "" });
  const [ds, setDs] = useState({ name: "", area: "", description: "" });
  const [ver, setVer] = useState("");

  const addSpawn = async () => {
    setErr(undefined);
    const m = sp.setpos.match(/setpos\s+(-?[\d.]+)\s+(-?[\d.]+)\s+(-?[\d.]+)/);
    try {
      await api.upsertSpawn({
        mapId, side: sp.side, spawnNumber: Number(sp.number), label: sp.label || null,
        posX: m ? Number(m[1]) : null, posY: m ? Number(m[2]) : null, posZ: m ? Number(m[3]) : null,
      });
      setSp({ ...sp, number: "", label: "", setpos: "" });
      spawns.reload();
    } catch (e) { setErr(e); }
  };
  const addDest = async () => {
    setErr(undefined);
    try {
      await api.upsertDestination({ mapId, name: ds.name, area: ds.area || null, description: ds.description || null });
      setDs({ name: "", area: "", description: "" });
      dests.reload();
    } catch (e) { setErr(e); }
  };
  const addVersion = async () => {
    setErr(undefined);
    try {
      const n = await api.registerMapVersion(mapId, ver);
      setVer("");
      setToast(`Map version recorded. ${n} lineup(s) flagged for re-check.`);
      maps.reload();
      lineups.reload();
    } catch (e) { setErr(e); }
  };

  return (
    <div className="page">
      <PageHead title={map?.name ?? mapId} sub={map ? `${poolLabel(map.poolStatus)} · ${map.internalName} · ${map.currentVersion ? `tracked version ${map.currentVersion}` : "no map version tracked yet"}` : undefined}>
        <Link className="btn primary" to={`/instant/${mapId}`}>Open instant smokes</Link>
        <Link className="btn" to={`/new?map=${mapId}`}>New lineup</Link>
      </PageHead>
      <ErrorLine error={err || spawns.error || dests.error || lineups.error} />

      <div className="grid cols-3" style={{ marginBottom: 18 }}>
        <div className="panel">
          <h2>Spawn positions</h2>
          <p className="muted" style={{ marginTop: -4 }}>Spawns come from parsed demos or from you (paste <code>getpos</code> output from CS2 to record exact coordinates).</p>
          {spawns.data?.length === 0 && <p className="faint">No spawns recorded for this map yet.</p>}
          <table className="t">
            <tbody>
              {spawns.data?.map((s) => (
                <tr key={s.id}>
                  <td><SideBadge side={s.side} /></td>
                  <td>#{s.spawnNumber}</td>
                  <td>{s.label ?? <span className="faint">—</span>}</td>
                  <td className="faint">{s.posX != null ? "coords" : "no coords"} · {s.origin}</td>
                  <td className="num"><button className="btn small ghost danger" onClick={() => api.deleteSpawn(s.id).then(spawns.reload)}>Remove</button></td>
                </tr>
              ))}
            </tbody>
          </table>
          <div className="row" style={{ marginTop: 12 }}>
            <select value={sp.side} onChange={(e) => setSp({ ...sp, side: e.target.value as Side })}>
              <option value="T">T</option><option value="CT">CT</option>
            </select>
            <input type="number" min={1} placeholder="#" style={{ width: 64 }} value={sp.number} onChange={(e) => setSp({ ...sp, number: e.target.value })} />
            <input type="text" placeholder="Label (optional)" style={{ flex: 1 }} value={sp.label} onChange={(e) => setSp({ ...sp, label: e.target.value })} />
          </div>
          <div className="row" style={{ marginTop: 8 }}>
            <input type="text" placeholder="setpos x y z (optional)" style={{ flex: 1 }} value={sp.setpos} onChange={(e) => setSp({ ...sp, setpos: e.target.value })} />
            <button className="btn" disabled={!sp.number} onClick={addSpawn}>Add spawn</button>
          </div>
        </div>

        <div className="panel">
          <h2>Destinations</h2>
          <p className="muted" style={{ marginTop: -4 }}>Be precise: “Mid Doors, top of frame (waterfall)” and “Mid Doors, ground” are different destinations.</p>
          {dests.data?.length === 0 && <p className="faint">No destinations recorded yet.</p>}
          <table className="t">
            <tbody>
              {dests.data?.map((d) => (
                <tr key={d.id}>
                  <td>{d.name}</td>
                  <td className="faint">{d.area ?? "—"}</td>
                  <td className="num">{d.lineupCount}</td>
                  <td className="num"><button className="btn small ghost danger" onClick={() => api.deleteDestination(d.id).then(dests.reload)}>Remove</button></td>
                </tr>
              ))}
            </tbody>
          </table>
          <div className="row" style={{ marginTop: 12 }}>
            <input type="text" placeholder="Destination name" style={{ flex: 1 }} value={ds.name} onChange={(e) => setDs({ ...ds, name: e.target.value })} />
            <input type="text" placeholder="Area (A, B, Mid…)" style={{ width: 120 }} value={ds.area} onChange={(e) => setDs({ ...ds, area: e.target.value })} />
          </div>
          <div className="row" style={{ marginTop: 8 }}>
            <input type="text" placeholder="Description (optional)" style={{ flex: 1 }} value={ds.description} onChange={(e) => setDs({ ...ds, description: e.target.value })} />
            <button className="btn" disabled={!ds.name.trim()} onClick={addDest}>Add destination</button>
          </div>
        </div>

        <div className="panel">
          <h2>Map version</h2>
          <p className="muted" style={{ marginTop: -4 }}>
            When Valve updates this map, record the new version. Every verified or recreated lineup tested on an older version is flagged for re-check.
          </p>
          <div className="kv" style={{ margin: "10px 0" }}>
            <dt>Current</dt><dd>{map?.currentVersion ?? "Not tracked"}</dd>
          </div>
          <div className="row">
            <input type="text" placeholder="e.g. 2026-12-10 update" style={{ flex: 1 }} value={ver} onChange={(e) => setVer(e.target.value)} />
            <button className="btn" disabled={!ver.trim()} onClick={addVersion}>Record version</button>
          </div>
        </div>
      </div>

      <h2>All lineups on {map?.name ?? mapId}</h2>
      {lineups.data?.length === 0 ? (
        <Empty title="No lineups for this map yet">Add spawns and destinations above, then create a lineup and attach your own CS2 screenshots. Lineups from parsed pro demos will appear here too.</Empty>
      ) : (
        lineups.data && <LineupGrid lineups={lineups.data} />
      )}
      <Toast msg={toast} onDone={() => setToast(null)} />
    </div>
  );
}
