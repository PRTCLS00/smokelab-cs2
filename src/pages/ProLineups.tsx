import { useState } from "react";
import { useNavigate } from "react-router-dom";
import { DemoImportPanel, DemoList } from "../components/DemoImport";
import { FilterBar } from "../components/FilterBar";
import { LineupGrid } from "../components/LineupCard";
import { Empty, ErrorLine, PageHead, useAsync } from "../components/ui";
import { api } from "../lib/api";
import { TECHNIQUES, label, prettyPlace } from "../lib/labels";
import type { LineupFilter, ProObservation } from "../lib/types";

/** Same rule as the lineup search: every word must appear somewhere. */
function obsMatches(o: ProObservation, f: LineupFilter): boolean {
  if (f.side && o.side !== f.side) return false;
  if (f.grenade && o.grenade !== f.grenade) return false;
  const text = [o.grenade, prettyPlace(o.throwPlace), prettyPlace(o.landPlace), o.player, o.team, o.tournament,
    (o.landElevation ?? 0) >= 48 ? "elevated waterfall" : ""].join(" ").toLowerCase();
  return (f.search ?? "").toLowerCase().split(/\s+/).filter(Boolean).every((w) => text.includes(w));
}

export default function ProLineups() {
  const [f, setF] = useState<LineupFilter>({});
  const lineups = useAsync(() => api.listLineups({ ...f, proOnly: true }), [JSON.stringify(f)]);
  const unmatched = useAsync(() => api.listObservations(f.mapId, true), [f.mapId]);
  const demos = useAsync(() => api.listDemoImports(), []);
  const nav = useNavigate();
  const [err, setErr] = useState<unknown>();
  const shown = (unmatched.data ?? []).filter((o) => obsMatches(o, f));
  const promote = async (id: number) => {
    setErr(undefined);
    try { nav(`/lineup/${await api.promoteObservation(id)}`); } catch (e) { setErr(e); }
  };
  const reload = () => { lineups.reload(); unmatched.reload(); demos.reload(); };
  return (
    <div className="page">
      <PageHead
        title="Pro Lineups"
        sub="Lineups backed by throws found in parsed professional demos. Usage counts are computed from those throws, never typed in. Every new one starts as “Seen in pro demo” until you recreate it in-game."
      />
      <DemoImportPanel onImported={reload} />
      {demos.data && demos.data.length < 3 && (
        <div className="callout" style={{ marginTop: 12 }}>
          SmokeLab comes with three parsed pro matches: B8 vs Vitality on Mirage (IEM Atlanta 2026), 9z vs PARIVISION on Inferno (XSE Pro League 2026)
          and RED Canids vs 9z on Nuke (BetBoom RUSH B! Summit 2026).{" "}
          <button className="btn small" onClick={async () => { await api.importStarterPack(); reload(); }}>Load the built-in pro matches</button>
        </div>
      )}
      <div style={{ height: 18 }} />
      <FilterBar value={f} onChange={setF} hide={["proOnly"]} />
      <ErrorLine error={err || lineups.error || unmatched.error || demos.error} />
      {lineups.data && lineups.data.length === 0 ? (
        <Empty title="No pro-backed lineups yet">
          Import a demo above. Each grenade thrown from a standstill (or from a spawn spot at round start) becomes a candidate lineup with a ready-to-paste
          setpos/setang. Moving throws are kept as observations and become a candidate once a pro throws the same one again.
        </Empty>
      ) : lineups.data && <LineupGrid lineups={lineups.data} />}
      {unmatched.data && unmatched.data.length > 0 && (
        <div className="panel" style={{ marginTop: 18 }}>
          <h2>All other pro throws ({shown.length === unmatched.data.length ? shown.length : `${shown.length} of ${unmatched.data.length}`})</h2>
          <p className="muted" style={{ marginTop: -4 }}>
            Throws seen only once, mostly made on the move. They become a lineup by themselves when the same throw shows up again in another round or demo,
            or press <b>Make a lineup</b> to keep one now. The map, side, grenade and search filters above apply here too.
          </p>
          {shown.length === 0 ? <p className="faint">No throw matches these filters.</p> : (
            <table className="t">
              <thead><tr><th>Map</th><th>Side</th><th>Grenade</th><th>From → to</th><th>How</th><th>Player</th><th>Team</th><th>Tournament</th><th>Date</th><th className="num">Round</th><th /></tr></thead>
              <tbody>
                {shown.slice(0, 300).map((o, i) => (
                  <tr key={o.id ?? i}>
                    <td>{o.mapId}</td><td>{o.side ?? "—"}</td><td>{o.grenade}</td>
                    <td>{prettyPlace(o.throwPlace) || "?"} → {prettyPlace(o.landPlace) || "?"}{(o.landElevation ?? 0) >= 48 && o.grenade === "smoke" ? <span className="badge plain" style={{ marginLeft: 6 }}>elevated</span> : null}</td>
                    <td>{label(TECHNIQUES, o.technique) || "—"}</td>
                    <td>{o.player}</td><td>{o.team ?? "—"}</td><td>{o.tournament ?? "—"}</td><td>{o.matchDate ?? "—"}</td><td className="num">{o.roundNumber ?? "—"}</td>
                    <td>{o.id != null && <button className="btn small" onClick={() => promote(o.id!)}>Make a lineup</button>}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          {shown.length > 300 && <p className="faint">Showing the first 300. Narrow it down with the filters above.</p>}
        </div>
      )}
      {demos.data && <DemoList demos={demos.data} onChange={reload} />}
    </div>
  );
}
