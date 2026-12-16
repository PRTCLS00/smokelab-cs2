import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { api, inDesktop } from "../lib/api";
import type { DemoImport, DemoImportResult, DemoMeta, DemoProgress } from "../lib/types";
import { ConfirmButton, ErrorLine } from "./ui";

const STAGE: Record<DemoProgress["stage"], string> = {
  reading: "Checking file",
  parsing: "Reading grenades, spawns and rounds",
  saving: "Saving",
  done: "Done",
};

/**
 * Import pro demos the person downloaded (HLTV, FACEIT...). Files are read
 * from disk only; SmokeLab never downloads demos or touches the running game.
 */
export function DemoImportPanel({ onImported }: { onImported: () => void }) {
  const [meta, setMeta] = useState<DemoMeta>({});
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState<DemoProgress | null>(null);
  const [results, setResults] = useState<DemoImportResult[] | null>(null);
  const [err, setErr] = useState<unknown>();
  const [hover, setHover] = useState(false);

  const run = async (paths: string[]) => {
    const dems = paths.filter((p) => p.toLowerCase().endsWith(".dem"));
    if (dems.length === 0) {
      setErr("No .dem files there. HLTV demos come as .rar archives: extract them first (Windows 11 opens .rar in File Explorer).");
      return;
    }
    setErr(undefined);
    setResults(null);
    setBusy(true);
    try {
      setResults(await api.importDemos(dems, meta));
      onImported();
    } catch (e) {
      setErr(e);
    } finally {
      setBusy(false);
      setProgress(null);
    }
  };

  useEffect(() => {
    if (!inDesktop()) return;
    const un = [
      listen<DemoProgress>("demo-progress", (e) => setProgress(e.payload)),
      getCurrentWebview().onDragDropEvent((e) => {
        if (e.payload.type === "over" || e.payload.type === "enter") setHover(true);
        else if (e.payload.type === "leave") setHover(false);
        else if (e.payload.type === "drop") {
          setHover(false);
          if (!busy) void run(e.payload.paths);
        }
      }),
    ];
    return () => un.forEach((p) => p.then((f) => f()));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [busy, meta]);

  const pickFiles = async () => {
    const r = await openDialog({ multiple: true, title: "Choose CS2 demo files", filters: [{ name: "CS2 demo", extensions: ["dem"] }] });
    if (Array.isArray(r) && r.length) void run(r);
    else if (typeof r === "string") void run([r]);
  };
  const pickFolder = async () => {
    const dir = await openDialog({ directory: true, title: "Choose a folder with demos" });
    if (typeof dir !== "string") return;
    try {
      void run(await api.findDemoFiles(dir));
    } catch (e) {
      setErr(e);
    }
  };

  return (
    <div className={`panel demo-drop ${hover ? "hover" : ""}`}>
      <h2>Import pro demos</h2>
      <p className="muted" style={{ marginTop: -4 }}>
        Download a match demo yourself (on HLTV: the match page, then <b>GOTV Demo</b>), extract the <code>.rar</code>, and drop the{" "}
        <code>.dem</code> files here. SmokeLab reads every grenade: player, team, round, throw spot, aim angle, how it was thrown and where it
        landed. It only reads files on disk. It never downloads demos and never touches the game.
      </p>
      <div className="grid cols-3" style={{ gap: 10, marginBottom: 10 }}>
        <label className="field">
          <span>Tournament (optional)</span>
          <input value={meta.tournament ?? ""} placeholder="Not in the demo file" onChange={(e) => setMeta({ ...meta, tournament: e.target.value })} />
        </label>
        <label className="field">
          <span>Match date (optional)</span>
          <input type="date" value={meta.matchDate ?? ""} onChange={(e) => setMeta({ ...meta, matchDate: e.target.value })} />
        </label>
        <label className="field">
          <span>Source page (optional)</span>
          <input value={meta.sourceUrl ?? ""} placeholder="https://www.hltv.org/matches/…" onChange={(e) => setMeta({ ...meta, sourceUrl: e.target.value })} />
        </label>
      </div>
      <div className="row">
        <button className="btn primary" disabled={busy} onClick={pickFiles}>Choose demo files…</button>
        <button className="btn" disabled={busy} onClick={pickFolder}>Import a folder…</button>
        <span className="faint">or drag .dem files onto this window</span>
      </div>
      {busy && (
        <p className="muted" style={{ marginBottom: 0 }}>
          {progress && progress.stage !== "done"
            ? `${progress.index + 1} of ${progress.total} · ${progress.fileName} · ${STAGE[progress.stage]}…`
            : "Starting…"}
        </p>
      )}
      <ErrorLine error={err} />
      {results && (
        <ul className="muted" style={{ margin: "10px 0 0", paddingLeft: 18 }}>
          {results.map((r, i) => (
            <li key={i}>
              <b>{r.fileName}</b>:{" "}
              {r.error ? (
                <span className="error">{r.error}</span>
              ) : r.alreadyImported ? (
                "already imported, nothing changed"
              ) : (
                <>
                  {r.reparsed && <>re-read with the newer parser · </>}
                  {r.teams.join(" vs ")} · {r.rounds} rounds · {r.observationsAdded} pro throws · {r.lineupsCreated} new candidate lineups ·{" "}
                  {r.lineupsMatched} matched lineups you already had · {r.instantCandidates} instant spawn throws · {r.spawnsAdded} new spawns
                  {r.unlinked > 0 && <> · {r.unlinked} moving throws kept as observations until seen again</>}
                  {r.warnings.length > 0 && <span className="faint"> ({r.warnings.join("; ")})</span>}
                </>
              )}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

export function DemoList({ demos, onChange }: { demos: DemoImport[]; onChange: () => void }) {
  const [edit, setEdit] = useState<number | null>(null);
  const [meta, setMeta] = useState<DemoMeta>({});
  const [err, setErr] = useState<unknown>();
  if (demos.length === 0) return null;
  const save = async (id: number) => {
    try {
      await api.setDemoMeta(id, meta);
      setEdit(null);
      onChange();
    } catch (e) {
      setErr(e);
    }
  };
  return (
    <div className="panel" style={{ marginTop: 18 }}>
      <h2>Parsed demos ({demos.length})</h2>
      <ErrorLine error={err} />
      <table className="t">
        <thead>
          <tr><th>Match (teams from the demo)</th><th>Map</th><th>Tournament</th><th>Date</th><th className="num">Throws</th><th className="num">New lineups</th><th>Build</th><th /></tr>
        </thead>
        <tbody>
          {demos.map((d) =>
            edit === d.id ? (
              <tr key={d.id}>
                <td>{d.teamA} vs {d.teamB}</td>
                <td>{d.mapId}</td>
                <td><input value={meta.tournament ?? ""} onChange={(e) => setMeta({ ...meta, tournament: e.target.value })} /></td>
                <td><input type="date" value={meta.matchDate ?? ""} onChange={(e) => setMeta({ ...meta, matchDate: e.target.value })} /></td>
                <td colSpan={3}><input style={{ width: "100%" }} placeholder="https://…" value={meta.sourceUrl ?? ""} onChange={(e) => setMeta({ ...meta, sourceUrl: e.target.value })} /></td>
                <td className="row"><button className="btn small primary" onClick={() => save(d.id)}>Save</button><button className="btn small ghost" onClick={() => setEdit(null)}>Cancel</button></td>
              </tr>
            ) : (
              <tr key={d.id}>
                <td title={d.fileName}>
                  {d.teamA && d.teamB ? `${d.teamA} vs ${d.teamB}` : d.fileName}
                  {d.sourceUrl && <> · <a href={d.sourceUrl} target="_blank" rel="noreferrer" style={{ color: "var(--accent-2)" }}>source</a></>}
                </td>
                <td>{d.mapId}</td>
                <td>{d.tournament ?? <span className="faint">not given</span>}</td>
                <td>{d.matchDate ?? <span className="faint">not given</span>}</td>
                <td className="num">{d.throws}</td>
                <td className="num">{d.lineupsCreated}</td>
                <td className="faint">{d.gameBuild ?? "—"}</td>
                <td className="row">
                  <button className="btn small" onClick={() => { setMeta({ tournament: d.tournament, matchDate: d.matchDate, sourceUrl: d.sourceUrl }); setEdit(d.id); }}>Edit</button>
                  <ConfirmButton className="btn small ghost" onConfirm={async () => { await api.deleteDemoImport(d.id); onChange(); }}>Remove</ConfirmButton>
                </td>
              </tr>
            ),
          )}
        </tbody>
      </table>
      <p className="faint" style={{ marginBottom: 0 }}>Removing a demo deletes its throws and any candidate lineup only it produced that you haven't touched. Lineups you recreated, verified, favorited or added screenshots to always stay.</p>
    </div>
  );
}
