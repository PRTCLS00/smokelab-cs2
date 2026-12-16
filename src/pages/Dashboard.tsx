import { Link } from "react-router-dom";
import { Empty, ErrorLine, PageHead, useAsync } from "../components/ui";
import { api } from "../lib/api";
import { poolLabel } from "../lib/labels";
import { tileStyle } from "../lib/mapStyle";

export default function Dashboard() {
  const stats = useAsync(() => api.dashboardStats(), []);
  const maps = useAsync(() => api.listMaps(), []);
  const s = stats.data;
  return (
    <div className="page">
      <PageHead title="Dashboard" sub="Your pro utility encyclopedia. Every count below comes from your local database: nothing is estimated or filled in." />
      <ErrorLine error={stats.error || maps.error} />
      {s && (
        <div className="grid cols-4" style={{ marginBottom: 18 }}>
          <div className="panel stat"><b>{s.verified}</b><span>Verified lineups</span></div>
          <div className="panel stat"><b>{s.observed}</b><span>Seen in pro demos, not yet tested</span></div>
          <div className="panel stat"><b>{s.proObservations}</b><span>Pro grenade throws parsed</span></div>
          <div className="panel stat"><b>{s.dueNow}</b><span>Lineups due for practice</span></div>
        </div>
      )}
      {s && s.lineups === 0 && (
        <div className="callout" style={{ marginBottom: 18 }}>
          <b>The lineup database is empty on purpose.</b> SmokeLab only lists lineups that come from real sources:
          pro demos you parse, lineup packs you import, or lineups you recreate and capture yourself in CS2. Start in{" "}
          <Link to="/maps" style={{ color: "var(--accent-2)" }}>Maps</Link> to add spawns and destinations, or import a pack in{" "}
          <Link to="/updates" style={{ color: "var(--accent-2)" }}>Updates</Link>.
        </div>
      )}
      <h2>Maps</h2>
      {maps.data && maps.data.length === 0 && <Empty title="No maps" />}
      <div className="grid cols-4">
        {maps.data?.map((m) => (
          <Link key={m.id} to={`/instant/${m.id}`} className="map-tile" style={tileStyle(m.id)}>
            <span className="internal mono">{m.internalName}</span>
            <span className="name">{m.name}</span>
            <span className="meta">
              <span>{poolLabel(m.poolStatus)}</span>
              <span>{m.verifiedCount} verified</span>
              <span>{m.spawnCount} spawns</span>
            </span>
          </Link>
        ))}
      </div>
    </div>
  );
}
