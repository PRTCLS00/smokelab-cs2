import type { Grenade, Level, Status } from "./types";

export const GRENADES: { id: Grenade; label: string }[] = [
  { id: "smoke", label: "Smoke" },
  { id: "flash", label: "Flash" },
  { id: "molotov", label: "Molotov" },
  { id: "incendiary", label: "Incendiary" },
  { id: "he", label: "HE grenade" },
  { id: "decoy", label: "Decoy" },
];

export const CATEGORIES: { id: string; label: string }[] = [
  { id: "instant", label: "Instant smokes" },
  { id: "standard", label: "Standard smokes" },
  { id: "advanced", label: "Advanced smokes" },
  { id: "waterfall", label: "Waterfall smokes" },
  { id: "deep", label: "Deep smokes" },
  { id: "one_way", label: "One-way smokes" },
  { id: "execute", label: "Execute smokes" },
  { id: "retake", label: "Retake smokes" },
  { id: "defensive", label: "Defensive smokes" },
  { id: "fake_execute", label: "Fake execute utility" },
  { id: "pop_flash", label: "Pop flashes" },
  { id: "support_flash", label: "Support flashes" },
  { id: "molotov", label: "Molotovs" },
  { id: "incendiary", label: "Incendiaries" },
  { id: "he", label: "HE grenades" },
  { id: "extinguish", label: "Smoke extinguishing" },
];

export const TECHNIQUES: { id: string; label: string }[] = [
  { id: "left_click", label: "Left click" },
  { id: "right_click", label: "Right click (underhand)" },
  { id: "left_right_click", label: "Left + right click" },
  { id: "jump_throw", label: "Jump throw" },
  { id: "run_jump_throw", label: "Run + jump throw" },
  { id: "walk_jump_throw", label: "Walk + jump throw" },
  { id: "run_throw", label: "Running throw" },
  { id: "walk_throw", label: "Walking throw" },
  { id: "crouch_throw", label: "Crouch throw" },
  { id: "crouch_jump_throw", label: "Crouch + jump throw" },
  { id: "other", label: "Other (see movement)" },
];

export const MEDIA_KINDS: { id: string; label: string }[] = [
  { id: "standing", label: "Standing position" },
  { id: "aim", label: "Aiming (full resolution)" },
  { id: "aim_zoom", label: "Magnified aim reference" },
  { id: "landing", label: "Landing position" },
  { id: "coverage_t", label: "Coverage from T side" },
  { id: "coverage_ct", label: "Coverage from CT side" },
  { id: "video", label: "Video demonstration" },
  { id: "other", label: "Other" },
];

export const STATUS_INFO: Record<Status, { label: string; hint: string }> = {
  verified: { label: "Verified", hint: "Reproduced and confirmed in-game on the current map version." },
  recreated: { label: "Recreated", hint: "Rebuilt and tested, not yet marked verified." },
  observed: { label: "Seen in pro demo", hint: "A pro threw this in a parsed demo. Not yet tested in-game." },
  needs_revalidation: { label: "Re-check", hint: "The map changed since this was verified. Test it again." },
  outdated: { label: "Outdated", hint: "No longer works on the current map version." },
};

export const LEVELS: { id: Level; label: string }[] = [
  { id: "unlearned", label: "Unlearned" },
  { id: "learning", label: "Learning" },
  { id: "practicing", label: "Practicing" },
  { id: "mastered", label: "Mastered" },
];

export const label = (list: { id: string; label: string }[], id?: string | null): string =>
  (id && list.find((x) => x.id === id)?.label) || id || "";

export const difficultyLabel = (d?: number | null): string =>
  d == null ? "Not rated" : ["", "Very easy", "Easy", "Medium", "Hard", "Very hard"][d] ?? String(d);

/** Pro usage line, built only from parsed demo rows. */
export function proUsage(count: number, last?: string | null): string {
  if (count <= 0) return "No pro usage recorded";
  const when = last ? `, last seen ${last.slice(0, 10)}` : "";
  return `${count} pro throw${count === 1 ? "" : "s"} recorded${when}`;
}

export function poolLabel(p: string): string {
  return p === "active_duty" ? "Active Duty" : p === "reserve" ? "Former Active Duty" : p === "retired" ? "Retired" : "Community";
}

/** Normalise a hotkey typed by the user into Tauri's accelerator format. */
export function normalizeHotkey(input: string): string {
  const parts = input
    .split("+")
    .map((p) => p.trim())
    .filter(Boolean);
  const mods: string[] = [];
  let key = "";
  for (const p of parts) {
    const l = p.toLowerCase();
    if (["ctrl", "control"].includes(l)) mods.push("Ctrl");
    else if (["alt", "option"].includes(l)) mods.push("Alt");
    else if (l === "shift") mods.push("Shift");
    else if (["super", "win", "cmd", "meta"].includes(l)) mods.push("Super");
    else key = p.length === 1 ? p.toUpperCase() : p[0].toUpperCase() + p.slice(1);
  }
  const order = ["Ctrl", "Alt", "Shift", "Super"];
  const uniq = order.filter((m) => mods.includes(m));
  return key ? [...uniq, key].join("+") : "";
}

/** Group lineups by spawn number for the instant grid. */
export function groupBySpawn<L extends { spawnId?: number | null }>(lineups: L[]): Map<number, L[]> {
  const m = new Map<number, L[]>();
  for (const l of lineups) {
    if (l.spawnId == null) continue;
    const arr = m.get(l.spawnId) ?? [];
    arr.push(l);
    m.set(l.spawnId, arr);
  }
  return m;
}

/** Valve nav place names, spaced out for reading: "TopofMid" -> "Top of Mid", "CTSpawn" -> "CT Spawn". */
export function prettyPlace(raw?: string | null): string {
  if (!raw) return "";
  let out = "";
  for (let i = 0; i < raw.length; i++) {
    const c = raw[i];
    const prev = raw[i - 1];
    const next = raw[i + 1];
    const up = (x?: string) => !!x && x >= "A" && x <= "Z";
    const low = (x?: string) => !!x && x >= "a" && x <= "z";
    const dig = (x?: string) => !!x && x >= "0" && x <= "9";
    if (i > 0 && up(c) && (low(prev) || dig(prev) || (up(prev) && low(next)))) out += " ";
    else if (i > 0 && dig(c) && (low(prev) || up(prev))) out += " ";
    out += c;
  }
  return out
    .split(" ")
    .flatMap((w) => (w.length > 3 && w.endsWith("of") && up0(w) ? [w.slice(0, -2), "of"] : [w]))
    .join(" ");
}
const up0 = (w: string) => w[0] >= "A" && w[0] <= "Z";

/** Console commands for a private practice server. Standard CS2 cvars. */
export const PRACTICE_CFG =
  "sv_cheats 1; bot_kick; mp_warmup_end; mp_freezetime 0; mp_roundtime_defuse 60; mp_buy_anywhere 1; mp_maxmoney 60000; mp_startmoney 60000; sv_infinite_ammo 1; ammo_grenade_limit_total 5; sv_grenade_trajectory_prac_pipreview 1; mp_restartgame 1";

export const GIVE_GRENADE: Record<string, string> = {
  smoke: "give weapon_smokegrenade",
  flash: "give weapon_flashbang",
  molotov: "give weapon_molotov",
  incendiary: "give weapon_incgrenade",
  he: "give weapon_hegrenade",
  decoy: "give weapon_decoy",
};
