import { useState } from "react";
import { Link } from "react-router-dom";
import { FilterBar } from "../components/FilterBar";
import { LineupGrid } from "../components/LineupCard";
import { Empty, ErrorLine, PageHead, useAsync } from "../components/ui";
import { api } from "../lib/api";
import type { LineupFilter } from "../lib/types";

export default function MyLineups() {
  const [f, setF] = useState<LineupFilter>({});
  const { data, error } = useAsync(() => api.listLineups({ ...f, userOnly: true }), [JSON.stringify(f)]);
  return (
    <div className="page">
      <PageHead title="My Lineups" sub="Lineups you created. Attach your own CS2 screenshots and videos on each lineup page.">
        <Link className="btn primary" to="/new">New lineup</Link>
      </PageHead>
      <FilterBar value={f} onChange={setF} />
      <ErrorLine error={error} />
      {data && data.length === 0 ? (
        <Empty title="You haven't created any lineups yet">Create one, stand on the spot in a private server, take screenshots (F12 in Steam) and attach them. Cropping and annotation tools come in phase 3.</Empty>
      ) : data && <LineupGrid lineups={data} />}
    </div>
  );
}
