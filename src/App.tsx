import { useEffect, useState } from "react";
import { HashRouter, NavLink, Route, Routes, useLocation, useNavigate } from "react-router-dom";
import { listen } from "@tauri-apps/api/event";
import { Icon } from "./components/Icons";
import { api, inDesktop } from "./lib/api";
import type { GsiStatus, RoundStart } from "./lib/types";
import Dashboard from "./pages/Dashboard";
import Maps from "./pages/Maps";
import MapDetail from "./pages/MapDetail";
import InstantSmokes from "./pages/InstantSmokes";
import UtilityLibrary from "./pages/UtilityLibrary";
import ProLineups from "./pages/ProLineups";
import Radar from "./pages/Radar";
import Favorites from "./pages/Favorites";
import Training from "./pages/Training";
import MyLineups from "./pages/MyLineups";
import LineupDetail from "./pages/LineupDetail";
import LineupEditor from "./pages/LineupEditor";
import Updates from "./pages/Updates";
import SettingsPage from "./pages/Settings";

const NAV = [
  { to: "/", label: "Dashboard", icon: Icon.dashboard, end: true },
  { to: "/maps", label: "Maps", icon: Icon.maps },
  { to: "/instant", label: "Instant Smokes", icon: Icon.instant },
  { to: "/library", label: "Utility Library", icon: Icon.library },
  { to: "/pro", label: "Pro Lineups", icon: Icon.pro },
  { to: "/radar", label: "Interactive Radar", icon: Icon.radar },
  { to: "/favorites", label: "Favorites", icon: Icon.fav },
  { to: "/training", label: "Training", icon: Icon.training },
  { to: "/mine", label: "My Lineups", icon: Icon.mine },
  { to: "/updates", label: "Updates", icon: Icon.updates },
  { to: "/settings", label: "Settings", icon: Icon.settings },
];

/** Listens for GSI round starts and hotkeys, and routes to the instant grid. */
function DesktopEvents({ onStatus }: { onStatus: (s: GsiStatus) => void }) {
  const nav = useNavigate();
  useEffect(() => {
    if (!inDesktop()) return;
    const go = (e: { payload: RoundStart }) => {
      const side = e.payload.side === "CT" ? "CT" : "T";
      nav(e.payload.mapId ? `/instant/${e.payload.mapId}?side=${side}` : "/instant");
    };
    const un = [
      listen<RoundStart>("round-start", go),
      listen<RoundStart>("open-instant", go),
      listen<GsiStatus>("gsi-status", (e) => onStatus(e.payload)),
    ];
    api.gsiInfo().then((i) => onStatus(i.status)).catch(() => {});
    return () => un.forEach((p) => p.then((f) => f()));
  }, [nav, onStatus]);
  return null;
}

function GsiFooter({ status }: { status: GsiStatus | null }) {
  const [, force] = useState(0);
  useEffect(() => {
    const t = setInterval(() => force((x) => x + 1), 5000);
    return () => clearInterval(t);
  }, []);
  const fresh = status?.lastMessageAt && Date.now() - Date.parse(status.lastMessageAt) < 30_000;
  return (
    <div className="sidebar-foot">
      <div className="gsi-pill">
        <span className={`dot ${fresh ? "on" : ""}`} />
        <span className="nl">{fresh ? `CS2 connected${status?.mapName ? ` · ${status.mapName}` : ""}` : "CS2 not connected"}</span>
      </div>
      {fresh && status?.team && (
        <div className="nl" style={{ marginTop: 4 }}>
          {status.team} side · {status.roundPhase ?? "—"}
        </div>
      )}
    </div>
  );
}

export default function App() {
  return (
    <HashRouter>
      <Shell />
    </HashRouter>
  );
}

function Shell() {
  const [gsi, setGsi] = useState<GsiStatus | null>(null);
  // The freeze-time grid gets the full width: the sidebar collapses to icons.
  const compact = useLocation().pathname.startsWith("/instant/");
  return (
    <>
      <DesktopEvents onStatus={setGsi} />
      <div className={`shell ${compact ? "compact" : ""}`}>
        <aside className="sidebar">
          <div className="brand">
            <img src="/logo.svg" alt="" />
            <b className="nl">
              SmokeLab <span>CS2</span>
            </b>
          </div>
          <nav className="nav">
            {NAV.map((n) => (
              <NavLink key={n.to} to={n.to} end={n.end} title={n.label}>
                {n.icon}
                <span className="nl">{n.label}</span>
              </NavLink>
            ))}
          </nav>
          <GsiFooter status={gsi} />
        </aside>
        <main className="main">
          <Routes>
            <Route path="/" element={<Dashboard />} />
            <Route path="/maps" element={<Maps />} />
            <Route path="/maps/:mapId" element={<MapDetail />} />
            <Route path="/instant" element={<InstantSmokes />} />
            <Route path="/instant/:mapId" element={<InstantSmokes />} />
            <Route path="/library" element={<UtilityLibrary />} />
            <Route path="/pro" element={<ProLineups />} />
            <Route path="/radar" element={<Radar />} />
            <Route path="/favorites" element={<Favorites />} />
            <Route path="/training" element={<Training />} />
            <Route path="/mine" element={<MyLineups />} />
            <Route path="/lineup/:id" element={<LineupDetail />} />
            <Route path="/edit/:id" element={<LineupEditor />} />
            <Route path="/new" element={<LineupEditor />} />
            <Route path="/updates" element={<Updates />} />
            <Route path="/settings" element={<SettingsPage />} />
          </Routes>
        </main>
      </div>
    </>
  );
}
