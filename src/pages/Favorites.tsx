import { useState } from "react";
import { FilterBar } from "../components/FilterBar";
import { LineupGrid } from "../components/LineupCard";
import { Empty, ErrorLine, PageHead, useAsync } from "../components/ui";
import { api } from "../lib/api";
import type { LineupFilter } from "../lib/types";

export default function Favorites() {
  const [f, setF] = useState<LineupFilter>({});
  const { data, error } = useAsync(() => api.listLineups({ ...f, favoritesOnly: true }), [JSON.stringify(f)]);
  return (
    <div className="page">
      <PageHead title="Favorites" sub="Lineups you starred." />
      <FilterBar value={f} onChange={setF} />
      <ErrorLine error={error} />
      {data && data.length === 0 ? <Empty title="No favorites yet">Open any lineup and press ☆ Favorite.</Empty> : data && <LineupGrid lineups={data} />}
    </div>
  );
}
