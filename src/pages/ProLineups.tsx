import { useState } from "react";
import { FilterBar } from "../components/FilterBar";
import { LineupGrid } from "../components/LineupCard";
import { Empty, ErrorLine, PageHead, useAsync } from "../components/ui";
import { api } from "../lib/api";
import type { LineupFilter } from "../lib/types";

export default function ProLineups() {
  const [f, setF] = useState<LineupFilter>({});
  const lineups = useAsync(() => api.listLineups({ ...f, proOnly: true }), [JSON.stringify(f)]);
  const unmatched = useAsync(() => api.listObservations(f.mapId, true), [f.mapId]);
  return (
    <div className="page">
      <PageHead title="Pro Lineups" sub="Lineups backed by throws found in parsed professional demos. Usage counts are computed from those throws, never typed in." />
      <FilterBar value={f} onChange={setF} hide={["proOnly"]} />
      <ErrorLine error={lineups.error || unmatched.error} />
      {lineups.data && lineups.data.length === 0 ? (
        <Empty title="No pro-backed lineups yet">
          The demo parser (phase 2, starting with Mirage) reads downloaded HLTV demos and records every grenade with player, team, match, round, throw position and aim angle.
          Each throw starts as “Seen in pro demo”. You test it in-game with the generated setpos/setang, attach screenshots, and it becomes Verified.
        </Empty>
      ) : lineups.data && <LineupGrid lineups={lineups.data} />}
      {unmatched.data && unmatched.data.length > 0 && (
        <div className="panel" style={{ marginTop: 18 }}>
          <h2>Pro throws not yet turned into lineups ({unmatched.data.length})</h2>
          <table className="t">
            <thead><tr><th>Map</th><th>Grenade</th><th>Player</th><th>Team</th><th>Tournament</th><th>Date</th><th className="num">Round</th></tr></thead>
            <tbody>
              {unmatched.data.slice(0, 200).map((o, i) => (
                <tr key={o.id ?? i}><td>{o.mapId}</td><td>{o.grenade}</td><td>{o.player}</td><td>{o.team ?? "—"}</td><td>{o.tournament ?? "—"}</td><td>{o.matchDate ?? "—"}</td><td className="num">{o.roundNumber ?? "—"}</td></tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
