import { useEffect, useState } from "react";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { ErrorLine, PageHead, Toast, useAsync } from "../components/ui";
import { api } from "../lib/api";
import { normalizeHotkey } from "../lib/labels";
import type { Settings } from "../lib/types";

export default function SettingsPage() {
  const loaded = useAsync(() => api.getSettings(), []);
  const info = useAsync(() => api.gsiInfo(), []);
  const app = useAsync(() => api.appInfo(), []);
  const [s, setS] = useState<Settings>();
  const [err, setErr] = useState<unknown>();
  const [toast, setToast] = useState<string | null>(null);
  const [cfg, setCfg] = useState<string | null>(null);

  useEffect(() => { if (loaded.data) setS(loaded.data); }, [loaded.data]);
  if (!s) return <div className="page"><ErrorLine error={loaded.error} /></div>;
  const set = (p: Partial<Settings>) => setS({ ...s, ...p });
  const dirty = JSON.stringify(s) !== JSON.stringify(loaded.data);
  const save = async () => {
    setErr(undefined);
    try {
      const saved = await api.saveSettings({ ...s, hotkeyToggle: normalizeHotkey(s.hotkeyToggle), hotkeyInstant: normalizeHotkey(s.hotkeyInstant) });
      setS(saved); loaded.reload(); info.reload(); setToast("Settings saved");
    } catch (e) { setErr(e); }
  };
  const install = async (choose: boolean) => {
    setErr(undefined);
    let dir: string | undefined;
    if (choose) {
      const d = await openDialog({ directory: true, title: "Choose …/game/csgo/cfg in your CS2 install" });
      if (typeof d !== "string") return;
      dir = d;
    }
    try { const p = await api.installGsiCfg(dir); setToast(`Installed ${p}. Restart CS2 to load it.`); info.reload(); loaded.reload(); } catch (e) { setErr(e); }
  };
  const g = info.data;

  return (
    <div className="page" style={{ maxWidth: 1100 }}>
      <PageHead title="Settings">
        <button className="btn primary" disabled={!dirty} onClick={save}>Save changes</button>
      </PageHead>
      <ErrorLine error={err} />
      <div className="grid cols-2">
        <div className="panel grid" style={{ gap: 12 }}>
          <h2>Game State Integration</h2>
          <p className="muted" style={{ margin: 0 }}>
            Valve's official GSI tells SmokeLab the map, your team and the round phase. It never sends your position, and SmokeLab
            doesn't read game memory or hook the game.
          </p>
          <label className="check"><input type="checkbox" checked={s.gsiEnabled} onChange={(e) => set({ gsiEnabled: e.target.checked })} /> Enable GSI listener</label>
          <label className="check"><input type="checkbox" checked={s.autoShowT} onChange={(e) => set({ autoShowT: e.target.checked })} /> Open the instant smoke grid at T-side freeze time</label>
          <label className="check"><input type="checkbox" checked={s.autoShowCt} onChange={(e) => set({ autoShowCt: e.target.checked })} /> Also at CT-side freeze time</label>
          <label className="check"><input type="checkbox" checked={s.autoHideOnLive} onChange={(e) => set({ autoHideOnLive: e.target.checked })} /> Hide when freeze time ends (only if SmokeLab opened itself)</label>
          <label className="field">Local port<input type="number" min={1024} max={65535} value={s.gsiPort} onChange={(e) => set({ gsiPort: Number(e.target.value) })} style={{ width: 120 }} /></label>
          <div className="callout">
            <div><b>Listener:</b> {g?.listening ? `listening on 127.0.0.1:${g.port}` : g?.error ?? "off"}</div>
            <div><b>Config file:</b> {g?.cfgInstalled ? "installed" : "not installed"}{g?.detectedCfgDir ? ` · ${g.detectedCfgDir}` : " · CS2 folder not found automatically"}</div>
            <div><b>Last message from CS2:</b> {g?.status.lastMessageAt ? new Date(g.status.lastMessageAt).toLocaleTimeString() : "never"}</div>
          </div>
          <div className="row">
            <button className="btn" onClick={() => install(false)} disabled={!g?.detectedCfgDir}>Install config file</button>
            <button className="btn" onClick={() => install(true)}>Choose CS2 cfg folder…</button>
            <button className="btn ghost" onClick={async () => setCfg(cfg ? null : await api.gsiCfgPreview())}>{cfg ? "Hide" : "Show"} file contents</button>
          </div>
          {cfg && <pre className="mono panel tight" style={{ margin: 0, whiteSpace: "pre-wrap" }}>{cfg}</pre>}
        </div>

        <div className="grid" style={{ gap: 14 }}>
          <div className="panel grid" style={{ gap: 12 }}>
            <h2>Keyboard shortcuts</h2>
            <p className="muted" style={{ margin: 0 }}>Global shortcuts work while CS2 has focus. SmokeLab appears without taking focus from the game.</p>
            <label className="field">Show / hide window<input type="text" value={s.hotkeyToggle} onChange={(e) => set({ hotkeyToggle: e.target.value })} placeholder="Ctrl+Alt+S" /></label>
            <label className="field">Open instant smokes for current map<input type="text" value={s.hotkeyInstant} onChange={(e) => set({ hotkeyInstant: e.target.value })} placeholder="Ctrl+Alt+G" /></label>
            {g && g.hotkeyErrors.length > 0 && <div className="error">Couldn't register: {g.hotkeyErrors.join(" · ")}</div>}
          </div>
          <div className="panel grid" style={{ gap: 12 }}>
            <h2>Window and learning</h2>
            <label className="check"><input type="checkbox" checked={s.alwaysOnTop} onChange={(e) => set({ alwaysOnTop: e.target.checked })} /> Keep SmokeLab above other windows</label>
            <label className="field">Default learning mode
              <select value={s.learningMode} onChange={(e) => set({ learningMode: e.target.value as Settings["learningMode"] })} style={{ width: 220 }}>
                <option value="reference">Reference (show everything)</option>
                <option value="memory">Memory (hide aim references)</option>
                <option value="exam">Exam</option>
              </select>
            </label>
            <label className="check"><input type="checkbox" checked={s.hideMastered} onChange={(e) => set({ hideMastered: e.target.checked })} /> Hide mastered lineups by default</label>
          </div>
          <div className="panel">
            <h2>About</h2>
            <dl className="kv">
              <dt>Version</dt><dd>{app.data?.version}</dd>
              <dt>Data folder</dt><dd className="mono" style={{ wordBreak: "break-all" }}>{app.data?.dataDir}</dd>
              <dt>Account</dt><dd>None needed. Everything stays on this PC.</dd>
            </dl>
          </div>
        </div>
      </div>
      <Toast msg={toast} onDone={() => setToast(null)} />
    </div>
  );
}
