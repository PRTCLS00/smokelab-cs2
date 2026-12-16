import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { FilterBar } from "../components/FilterBar";
import { LineupGrid } from "../components/LineupCard";
import { Empty, ErrorLine, PageHead, useAsync } from "../components/ui";
import { api } from "../lib/api";
import { CATEGORIES } from "../lib/labels";
import type { LineupFilter } from "../lib/types";

export default function UtilityLibrary() {
  const [f, setF] = useState<LineupFilter>({});
  useEffect(() => {
    api.getSettings().then((s) => s.hideMastered && setF((x) => ({ ...x, hideMastered: true }))).catch(() => {});
  }, []);
  const { data, error } = useAsync(() => api.listLineups(f), [JSON.stringify(f)]);
  return (
    <div className="page">
      <PageHead title="Utility Library" sub="All smokes, flashes, molotovs and HE grenades. Filter by map, site, side, destination, difficulty and pro usage.">
        <Link className="btn primary" to="/new">New lineup</Link>
      </PageHead>
      <div className="chips" style={{ marginBottom: 14 }}>
        <button className={`chip ${!f.category ? "on" : ""}`} onClick={() => setF({ ...f, category: undefined })}>All</button>
        {CATEGORIES.map((c) => (
          <button key={c.id} className={`chip ${f.category === c.id ? "on" : ""}`} onClick={() => setF({ ...f, category: c.id })}>{c.label}</button>
        ))}
      </div>
      <FilterBar value={f} onChange={setF} hide={["category"]} />
      <ErrorLine error={error} />
      {data && data.length === 0 ? (
        <Empty title="No lineups match">The library only holds lineups from real sources. Import a pack, parse pro demos (coming in phase 2), or create and capture your own.</Empty>
      ) : (
        data && <LineupGrid lineups={data} />
      )}
    </div>
  );
}
