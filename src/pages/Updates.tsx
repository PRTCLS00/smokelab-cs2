import { useState } from "react";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
import { ErrorLine, PageHead, Toast, useAsync } from "../components/ui";
import { api } from "../lib/api";
import { poolLabel } from "../lib/labels";
import type { ImportResult } from "../lib/types";

export default function Updates() {
  const history = useAsync(() => api.updateHistory(), []);
  const cov = useAsync(() => api.coverage(), []);
  const maps = useAsync(() => api.listMaps(), []);
  const [check, setCheck] = useState<string | null>(null);
  const [result, setResult] = useState<ImportResult | null>(null);
  const [err, setErr] = useState<unknown>();
  const [toast, setToast] = useState<string | null>(null);
  const [exportMap, setExportMap] = useState("");
  const [mineOnly, setMineOnly] = useState(true);

  const doImport = async () => {
    setErr(undefined);
    const dir = await openDialog({ directory: true, title: "Choose a lineup pack folder" });
    if (typeof dir !== "string") return;
    try {
      setResult(await api.importPack(dir));
      history.reload(); cov.reload();
    } catch (e) { setErr(e); }
  };
  const doExport = async () => {
    setErr(undefined);
    const dir = await openDialog({ directory: true, title: "Choose an empty folder for the pack" });
    if (typeof dir !== "string") return;
    try {
      const n = await api.exportPack(dir, mineOnly ? "My SmokeLab lineups" : "SmokeLab lineups", exportMap || null, mineOnly);
      setToast(`Exported ${n} lineup(s) with their media.`);
    } catch (e) { setErr(e); }
  };
  const exportCoverage = async () => {
    const path = await saveDialog({ defaultPath: "smokelab-coverage.md", filters: [{ name: "Markdown", extensions: ["md"] }] });
    if (!path) return;
    try { await api.saveTextFile(path, await api.coverageMarkdown()); setToast("Coverage report saved."); } catch (e) { setErr(e); }
  };

  return (
    <div className="page">
      <PageHead title="Updates" sub="The lineup database updates independently from the app, through lineup packs and parsed pro demos (Pro Lineups page)." />
      <ErrorLine error={err} />
      <div className="grid cols-3" style={{ marginBottom: 18 }}>
        <div className="panel">
          <h2>Online updates</h2>
          <button className="btn" onClick={async () => setCheck((await api.checkForUpdates()).message)}>Check for updates</button>
          {check && <p className="muted">{check}</p>}
        </div>
        <div className="panel">
          <h2>Import a lineup pack</h2>
          <p className="muted" style={{ marginTop: -4 }}>A folder with <code>smokelab-pack.json</code> and its screenshots. Duplicates are detected by ID and by identical throw position and angle.</p>
          <button className="btn primary" onClick={doImport}>Import pack…</button>
          {result && (
            <p className="muted">
              {result.added} added · {result.updated} updated · {result.duplicates} duplicates skipped · {result.observationsAdded} pro throws · {result.mediaCopied} media files
              {result.warnings.length > 0 && <><br /><span className="error">{result.warnings.join(" · ")}</span></>}
            </p>
          )}
        </div>
        <div className="panel">
          <h2>Export a lineup pack</h2>
          <div className="row">
            <select value={exportMap} onChange={(e) => setExportMap(e.target.value)}>
              <option value="">All maps</option>
              {maps.data?.map((m) => <option key={m.id} value={m.id}>{m.name}</option>)}
            </select>
            <label className="check"><input type="checkbox" checked={mineOnly} onChange={(e) => setMineOnly(e.target.checked)} /> Only my lineups</label>
          </div>
          <button className="btn" style={{ marginTop: 10 }} onClick={doExport}>Export…</button>
        </div>
      </div>

      <div className="panel" style={{ marginBottom: 18 }}>
        <div className="row" style={{ marginBottom: 8 }}>
          <h2 style={{ margin: 0 }}>Database coverage</h2>
          <div className="spacer" />
          <button className="btn small" onClick={exportCoverage}>Save report as Markdown…</button>
        </div>
        <table className="t">
          <thead><tr><th>Map</th><th>Pool</th><th className="num">T spawns</th><th className="num">CT spawns</th><th className="num">Verified</th><th className="num">Recreated</th><th className="num">Seen in pro demos</th><th className="num">Re-check</th><th className="num">Pro demos</th><th className="num">Pro throws</th><th>Spawns without verified instant smoke</th></tr></thead>
          <tbody>
            {cov.data?.map((m) => (
              <tr key={m.mapId}>
                <td>{m.name}</td><td className="faint">{poolLabel(m.poolStatus)}</td>
                <td className="num">{m.tSpawns}</td><td className="num">{m.ctSpawns}</td>
                <td className="num" style={{ color: m.verified ? "var(--ok)" : undefined }}>{m.verified}</td>
                <td className="num">{m.recreated}</td><td className="num">{m.observed}</td><td className="num">{m.needsRevalidation}</td><td className="num">{m.demosParsed}</td><td className="num">{m.proObservations}</td>
                <td className="faint">{m.tSpawns + m.ctSpawns === 0 ? "No spawns recorded" : m.spawnsWithoutVerifiedInstant.map((s) => `${s.side}${s.spawnNumber}`).join(", ") || "None"}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="panel">
        <h2>Update history</h2>
        {history.data?.length === 0 && <p className="faint">No updates yet.</p>}
        <table className="t">
          <tbody>
            {history.data?.map((h) => (
              <tr key={h.id}><td className="faint" style={{ width: 170 }}>{new Date(h.at).toLocaleString()}</td><td>{h.summary}</td></tr>
            ))}
          </tbody>
        </table>
      </div>
      <Toast msg={toast} onDone={() => setToast(null)} />
    </div>
  );
}
