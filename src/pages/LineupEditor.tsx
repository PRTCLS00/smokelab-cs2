import { useEffect, useState } from "react";
import { Link, useNavigate, useParams, useSearchParams } from "react-router-dom";
import { ErrorLine, PageHead, useAsync } from "../components/ui";
import { api } from "../lib/api";
import { CATEGORIES, GRENADES, TECHNIQUES } from "../lib/labels";
import type { Destination, LineupInput, SourceRef, Spawn } from "../lib/types";

const blank = (mapId: string): LineupInput => ({
  mapId, side: "T", grenade: "smoke", title: "", isInstant: false, categories: [], sources: [],
});

/** Create or correct a lineup. Screenshots are attached on the lineup page after saving. */
export default function LineupEditor() {
  const { id } = useParams();
  const [qs] = useSearchParams();
  const nav = useNavigate();
  const maps = useAsync(() => api.listMaps(), []);
  const [f, setF] = useState<LineupInput>(blank(qs.get("map") ?? "ancient"));
  const [spawns, setSpawns] = useState<Spawn[]>([]);
  const [dests, setDests] = useState<Destination[]>([]);
  const [err, setErr] = useState<unknown>();
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!id) return;
    api.getLineup(Number(id)).then((d) => {
      const s = d.summary;
      setF({
        id: s.id, mapId: s.mapId, side: s.side, grenade: s.grenade, title: s.title, destinationId: s.destinationId,
        spawnId: s.spawnId, isInstant: s.isInstant, throwTechnique: s.throwTechnique, movement: s.movement, timing: d.timing,
        deploymentTimeMs: d.deploymentTimeMs, difficulty: s.difficulty, tacticalPurpose: d.tacticalPurpose,
        commonMistakes: d.commonMistakes, qualityNotes: d.qualityNotes, variantGroup: d.variantGroup, variantNotes: d.variantNotes,
        setpos: d.setpos, setang: d.setang, categories: s.categories.filter((c) => c !== "instant"), sources: d.sources,
      });
    }).catch(setErr);
  }, [id]);

  useEffect(() => {
    api.listSpawns(f.mapId, f.side).then(setSpawns).catch(() => setSpawns([]));
    api.listDestinations(f.mapId).then(setDests).catch(() => setDests([]));
  }, [f.mapId, f.side]);

  const set = (p: Partial<LineupInput>) => setF((x) => ({ ...x, ...p }));
  const txt = (k: keyof LineupInput) => ({
    value: (f[k] as string | null | undefined) ?? "",
    onChange: (e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>) => set({ [k]: e.target.value || null } as Partial<LineupInput>),
  });
  const toggleCat = (c: string) => set({ categories: f.categories.includes(c) ? f.categories.filter((x) => x !== c) : [...f.categories, c] });
  const setSource = (i: number, p: Partial<SourceRef>) => set({ sources: f.sources.map((s, j) => (j === i ? { ...s, ...p } : s)) });

  const save = async () => {
    setSaving(true);
    setErr(undefined);
    try {
      const newId = await api.upsertLineup({ ...f, spawnId: f.isInstant ? f.spawnId : f.spawnId ?? null });
      nav(`/lineup/${newId}`);
    } catch (e) {
      setErr(e);
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="page" style={{ maxWidth: 1100 }}>
      <PageHead title={id ? "Edit lineup" : "New lineup"} sub="Describe exactly what you tested in-game. You'll attach your CS2 screenshots on the next screen.">
        <Link className="btn ghost" to={id ? `/lineup/${id}` : "/mine"}>Cancel</Link>
        <button className="btn primary" disabled={saving || !f.title.trim()} onClick={save}>Save</button>
      </PageHead>
      <ErrorLine error={err} />
      <div className="grid cols-2">
        <div className="panel grid" style={{ gap: 12 }}>
          <label className="field">Title<input type="text" {...txt("title")} placeholder="e.g. Ancient T spawn 3 → Mid Donut, deep" /></label>
          <div className="grid cols-3">
            <label className="field">Map
              <select value={f.mapId} onChange={(e) => set({ mapId: e.target.value, spawnId: null, destinationId: null })}>
                {maps.data?.map((m) => <option key={m.id} value={m.id}>{m.name}</option>)}
              </select>
            </label>
            <label className="field">Side
              <select value={f.side} onChange={(e) => set({ side: e.target.value as "T" | "CT", spawnId: null })}><option value="T">T</option><option value="CT">CT</option></select>
            </label>
            <label className="field">Grenade
              <select value={f.grenade} onChange={(e) => set({ grenade: e.target.value as LineupInput["grenade"] })}>
                {GRENADES.map((g) => <option key={g.id} value={g.id}>{g.label}</option>)}
              </select>
            </label>
          </div>
          <label className="field">Destination
            <select value={f.destinationId ?? ""} onChange={(e) => set({ destinationId: e.target.value ? Number(e.target.value) : null })}>
              <option value="">— none —</option>
              {dests.map((d) => <option key={d.id} value={d.id}>{d.name}{d.area ? ` (${d.area})` : ""}</option>)}
            </select>
            {dests.length === 0 && <span className="faint">Add destinations on the <Link to={`/maps/${f.mapId}`} style={{ color: "var(--accent-2)" }}>map page</Link>.</span>}
          </label>
          <label className="check"><input type="checkbox" checked={f.isInstant} onChange={(e) => set({ isInstant: e.target.checked })} /> Instant spawn lineup (thrown from a spawn position)</label>
          {f.isInstant && (
            <label className="field">Spawn
              <select value={f.spawnId ?? ""} onChange={(e) => set({ spawnId: e.target.value ? Number(e.target.value) : null })}>
                <option value="">— choose —</option>
                {spawns.map((s) => <option key={s.id} value={s.id}>#{s.spawnNumber}{s.label ? ` · ${s.label}` : ""}</option>)}
              </select>
            </label>
          )}
          <div className="grid cols-2">
            <label className="field">Throw technique
              <select value={f.throwTechnique ?? ""} onChange={(e) => set({ throwTechnique: e.target.value || null })}>
                <option value="">— choose —</option>
                {TECHNIQUES.map((t) => <option key={t.id} value={t.id}>{t.label}</option>)}
              </select>
            </label>
            <label className="field">Difficulty
              <select value={f.difficulty ?? ""} onChange={(e) => set({ difficulty: e.target.value ? Number(e.target.value) : null })}>
                <option value="">Not rated</option>
                {[1, 2, 3, 4, 5].map((n) => <option key={n} value={n}>{["", "Very easy", "Easy", "Medium", "Hard", "Very hard"][n]}</option>)}
              </select>
            </label>
          </div>
          <label className="field">Movement requirements<input type="text" {...txt("movement")} placeholder="e.g. Hold W, release at the line, jump-throw" /></label>
          <label className="field">Timing<input type="text" {...txt("timing")} placeholder="e.g. Throw at 0:14 freeze time remaining" /></label>
          <label className="field">Measured deployment time (ms, only if you timed it)
            <input type="number" value={f.deploymentTimeMs ?? ""} onChange={(e) => set({ deploymentTimeMs: e.target.value ? Number(e.target.value) : null })} />
          </label>
          <div className="grid cols-2">
            <label className="field">setpos<input type="text" {...txt("setpos")} placeholder="setpos x y z" className="mono" /></label>
            <label className="field">setang<input type="text" {...txt("setang")} placeholder="setang pitch yaw 0" className="mono" /></label>
          </div>
        </div>

        <div className="panel grid" style={{ gap: 12 }}>
          <div className="field">Categories
            <div className="chips">
              {CATEGORIES.filter((c) => c.id !== "instant").map((c) => (
                <button key={c.id} type="button" className={`chip ${f.categories.includes(c.id) ? "on" : ""}`} onClick={() => toggleCat(c.id)}>{c.label}</button>
              ))}
            </div>
          </div>
          <label className="field">Tactical purpose<textarea {...txt("tacticalPurpose")} /></label>
          <label className="field">Smoke quality (landing height, gaps, one-way, depth, exposure)<textarea {...txt("qualityNotes")} /></label>
          <label className="field">Common mistakes<textarea {...txt("commonMistakes")} /></label>
          <div className="grid cols-2">
            <label className="field">Variation group<input type="text" {...txt("variantGroup")} placeholder="Same text links variations" /></label>
            <label className="field">How this variation differs<input type="text" {...txt("variantNotes")} /></label>
          </div>
          <div className="field">Sources (where you learned it; with permission/attribution)
            {f.sources.map((s, i) => (
              <div className="row" key={i}>
                <select value={s.kind} onChange={(e) => setSource(i, { kind: e.target.value })}>
                  {["video", "stream", "hltv_demo", "article", "database", "user"].map((k) => <option key={k} value={k}>{k}</option>)}
                </select>
                <input type="text" placeholder="Title / author" value={s.title ?? ""} onChange={(e) => setSource(i, { title: e.target.value })} style={{ flex: 1 }} />
                <input type="text" placeholder="URL" value={s.url ?? ""} onChange={(e) => setSource(i, { url: e.target.value })} style={{ flex: 1 }} />
                <button className="btn small ghost danger" onClick={() => set({ sources: f.sources.filter((_, j) => j !== i) })}>×</button>
              </div>
            ))}
            <button className="btn small" style={{ alignSelf: "flex-start" }} onClick={() => set({ sources: [...f.sources, { kind: "video" }] })}>Add source</button>
          </div>
        </div>
      </div>
    </div>
  );
}
