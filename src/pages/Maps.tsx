import { Link } from "react-router-dom";
import { ErrorLine, PageHead, useAsync } from "../components/ui";
import { api } from "../lib/api";
import { poolLabel } from "../lib/labels";
import { tileStyle } from "../lib/mapStyle";
import type { MapInfo } from "../lib/types";

function Tiles({ maps }: { maps: MapInfo[] }) {
  return (
    <div className="grid cols-4">
      {maps.map((m) => (
        <Link key={m.id} to={`/maps/${m.id}`} className="map-tile" style={tileStyle(m.id)}>
          <span className="internal mono">{m.internalName}</span>
          <span className="name">{m.name}</span>
          <span className="meta">
            <span>{m.lineupCount} lineups</span>
            <span>{m.verifiedCount} verified</span>
            <span>{m.currentVersion ? `version ${m.currentVersion}` : "version not tracked yet"}</span>
          </span>
        </Link>
      ))}
    </div>
  );
}

export default function Maps() {
  const { data, error } = useAsync(() => api.listMaps(), []);
  const active = data?.filter((m) => m.poolStatus === "active_duty") ?? [];
  const other = data?.filter((m) => m.poolStatus !== "active_duty") ?? [];
  return (
    <div className="page">
      <PageHead
        title="Maps"
        sub={
          <>
            Active Duty pool as checked on {data?.[0]?.poolCheckedAt ?? "—"}: Premier Season 5 uses Ancient, Anubis, Cache, Dust II,
            Inferno, Mirage and Nuke. Overpass, Train and Vertigo are former Active Duty maps and stay supported.
          </>
        }
      />
      <ErrorLine error={error} />
      <h2>{poolLabel("active_duty")}</h2>
      <Tiles maps={active} />
      <h2 style={{ marginTop: 26 }}>{poolLabel("reserve")}</h2>
      <Tiles maps={other} />
    </div>
  );
}
