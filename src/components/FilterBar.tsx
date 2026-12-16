import { useEffect, useState } from "react";
import { api } from "../lib/api";
import { CATEGORIES, GRENADES } from "../lib/labels";
import type { Destination, LineupFilter, MapInfo, Status } from "../lib/types";

const STATUS_OPTS: { id: string; label: string; statuses?: Status[] }[] = [
  { id: "all", label: "Any status" },
  { id: "verified", label: "Verified only", statuses: ["verified"] },
  { id: "tested", label: "Verified + recreated", statuses: ["verified", "recreated"] },
  { id: "observed", label: "Seen in pro demos only", statuses: ["observed"] },
  { id: "recheck", label: "Needs re-check", statuses: ["needs_revalidation"] },
];

export function FilterBar({ value, onChange, hide = [] }: {
  value: LineupFilter;
  onChange: (f: LineupFilter) => void;
  hide?: (keyof LineupFilter)[];
}) {
  const [maps, setMaps] = useState<MapInfo[]>([]);
  const [dests, setDests] = useState<Destination[]>([]);
  useEffect(() => {
    api.listMaps().then(setMaps).catch(() => {});
  }, []);
  useEffect(() => {
    if (value.mapId) api.listDestinations(value.mapId).then(setDests).catch(() => setDests([]));
    else setDests([]);
  }, [value.mapId]);
  const areas = [...new Set(dests.map((d) => d.area).filter(Boolean))] as string[];
  const set = (patch: Partial<LineupFilter>) => onChange({ ...value, ...patch });
  const statusId = STATUS_OPTS.find((o) => JSON.stringify(o.statuses) === JSON.stringify(value.statuses))?.id ?? "all";
  const show = (k: keyof LineupFilter) => !hide.includes(k);

  return (
    <div className="filters">
      <input type="search" placeholder="Search lineups…" value={value.search ?? ""} onChange={(e) => set({ search: e.target.value || undefined })} style={{ width: 200 }} />
      {show("mapId") && (
        <select value={value.mapId ?? ""} onChange={(e) => set({ mapId: e.target.value || undefined, destinationId: undefined, area: undefined })}>
          <option value="">All maps</option>
          {maps.map((m) => <option key={m.id} value={m.id}>{m.name}</option>)}
        </select>
      )}
      {show("side") && (
        <select value={value.side ?? ""} onChange={(e) => set({ side: (e.target.value || undefined) as LineupFilter["side"] })}>
          <option value="">Both sides</option>
          <option value="T">T side</option>
          <option value="CT">CT side</option>
        </select>
      )}
      {show("grenade") && (
        <select value={value.grenade ?? ""} onChange={(e) => set({ grenade: (e.target.value || undefined) as LineupFilter["grenade"] })}>
          <option value="">All grenades</option>
          {GRENADES.map((g) => <option key={g.id} value={g.id}>{g.label}</option>)}
        </select>
      )}
      {show("category") && (
        <select value={value.category ?? ""} onChange={(e) => set({ category: e.target.value || undefined })}>
          <option value="">All categories</option>
          {CATEGORIES.map((c) => <option key={c.id} value={c.id}>{c.label}</option>)}
        </select>
      )}
      {value.mapId && areas.length > 0 && (
        <select value={value.area ?? ""} onChange={(e) => set({ area: e.target.value || undefined })}>
          <option value="">All sites/areas</option>
          {areas.map((a) => <option key={a} value={a}>{a}</option>)}
        </select>
      )}
      {value.mapId && dests.length > 0 && (
        <select value={value.destinationId ?? ""} onChange={(e) => set({ destinationId: e.target.value ? Number(e.target.value) : undefined })}>
          <option value="">All destinations</option>
          {dests.map((d) => <option key={d.id} value={d.id}>{d.name}</option>)}
        </select>
      )}
      <select value={value.maxDifficulty ?? ""} onChange={(e) => set({ maxDifficulty: e.target.value ? Number(e.target.value) : undefined })}>
        <option value="">Any difficulty</option>
        <option value="2">Easy or easier</option>
        <option value="3">Medium or easier</option>
        <option value="4">Hard or easier</option>
      </select>
      <select value={statusId} onChange={(e) => set({ statuses: STATUS_OPTS.find((o) => o.id === e.target.value)?.statuses })}>
        {STATUS_OPTS.map((o) => <option key={o.id} value={o.id}>{o.label}</option>)}
      </select>
      <label className="check" title="Uses the match dates you entered for imported demos"><input type="checkbox" checked={!!value.proWithinDays} onChange={(e) => set({ proWithinDays: e.target.checked ? 90 : undefined })} /> Pros used it in the last 90 days</label>
      {show("proOnly") && (
        <label className="check"><input type="checkbox" checked={!!value.proOnly} onChange={(e) => set({ proOnly: e.target.checked || undefined })} /> Pro-used only</label>
      )}
      {show("hideMastered") && (
        <label className="check"><input type="checkbox" checked={!!value.hideMastered} onChange={(e) => set({ hideMastered: e.target.checked || undefined })} /> Hide mastered</label>
      )}
    </div>
  );
}
