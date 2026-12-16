import { PageHead } from "../components/ui";

/** Placeholder until phase 4: needs radar images and transforms from the user's own CS2 install. */
export default function Radar() {
  return (
    <div className="page">
      <PageHead title="Interactive Radar" sub="Overhead map with every throw position, trajectory and landing spot." />
      <div className="callout">
        <b>Arrives in phase 4.</b> The radar uses the official overview images and coordinate transforms from your own CS2 install
        (<code>game/csgo/resource/overviews</code>), so SmokeLab doesn't redistribute Valve's files or guess positions.
        The database already stores exact throw and landing coordinates for every lineup and pro throw, so the radar will plot
        real data with filters for grenade type, side, pro-only, favorites and unmastered lineups, plus zoom and pan.
      </div>
    </div>
  );
}
