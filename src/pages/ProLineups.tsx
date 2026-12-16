import { useState } from "react";
import { DemoImportPanel, DemoList } from "../components/DemoImport";
import { FilterBar } from "../components/FilterBar";
import { LineupGrid } from "../components/LineupCard";
import { Empty, ErrorLine, PageHead, useAsync } from "../components/ui";
import { api } from "../lib/api";
import { TECHNIQUES, label, prettyPlace } from "../lib/labels";
import type { LineupFilter } from "../lib/types";

export default function ProLineups() {
  const [f, setF] = useState<LineupFilter>({});
  const lineups = useAsync(() => api.listLineups({ ...f, proOnly: true }), [JSON.stringify(f)]);
  const unmatched = useAsync(() => api.listObservations(f.mapId, true), [f.mapId]);
  const demos = useAsync(() => api.listDemoImports(), []);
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
      <ErrorLine error={lineups.error || unmatched.error || demos.error} />
      {lineups.data && lineups.data.length === 0 ? (
        <Empty title="No pro-backed lineups yet">
          Import a demo above. Each grenade thrown from a standstill (or from a spawn spot at round start) becomes a candidate lineup with a ready-to-paste
          setpos/setang. Moving throws are kept as observations and become a candidate once a pro throws the same one again.
        </Empty>
      ) : lineups.data && <LineupGrid lineups={lineups.data} />}
      {unmatched.data && unmatched.data.length > 0 && (
        <div className="panel" style={{ marginTop: 18 }}>
          <h2>Pro throws not yet turned into lineups ({unmatched.data.length})</h2>
          <p className="muted" style={{ marginTop: -4 }}>Mostly throws made on the move, seen once. They become a candidate lineup automatically when a matching throw shows up in another round or demo.</p>
          <table className="t">
            <thead><tr><th>Map</th><th>Side</th><th>Grenade</th><th>From → to</th><th>How</th><th>Player</th><th>Team</th><th>Tournament</th><th>Date</th><th className="num">Round</th></tr></thead>
            <tbody>
              {unmatched.data.slice(0, 300).map((o, i) => (
                <tr key={o.id ?? i}>
                  <td>{o.mapId}</td><td>{o.side ?? "—"}</td><td>{o.grenade}</td>
                  <td>{prettyPlace(o.throwPlace) || "?"} → {prettyPlace(o.landPlace) || "?"}</td>
                  <td>{label(TECHNIQUES, o.technique) || "—"}</td>
                  <td>{o.player}</td><td>{o.team ?? "—"}</td><td>{o.tournament ?? "—"}</td><td>{o.matchDate ?? "—"}</td><td className="num">{o.roundNumber ?? "—"}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      {demos.data && <DemoList demos={demos.data} onChange={reload} />}
    </div>
  );
}
