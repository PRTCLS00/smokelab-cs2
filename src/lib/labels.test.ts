import { describe, expect, it } from "vitest";
import { difficultyLabel, groupBySpawn, normalizeHotkey, proUsage } from "./labels";

describe("normalizeHotkey", () => {
  it("orders modifiers and capitalises keys", () => {
    expect(normalizeHotkey("shift + ctrl + g")).toBe("Ctrl+Shift+G");
    expect(normalizeHotkey("alt+f1")).toBe("Alt+F1");
    expect(normalizeHotkey("ctrl+alt")).toBe("");
  });
});

describe("proUsage", () => {
  it("never claims usage without recorded throws", () => {
    expect(proUsage(0)).toBe("No pro usage recorded");
    expect(proUsage(1, "2026-11-30")).toBe("1 pro throw recorded, last seen 2026-11-30");
    expect(proUsage(4)).toBe("4 pro throws recorded");
  });
});

describe("groupBySpawn", () => {
  it("groups by spawn and skips non-instant", () => {
    const g = groupBySpawn([{ spawnId: 1 }, { spawnId: 2 }, { spawnId: 1 }, { spawnId: null }]);
    expect(g.get(1)?.length).toBe(2);
    expect(g.get(2)?.length).toBe(1);
    expect(g.size).toBe(2);
  });
});

describe("difficultyLabel", () => {
  it("labels ratings", () => {
    expect(difficultyLabel(null)).toBe("Not rated");
    expect(difficultyLabel(5)).toBe("Very hard");
  });
});

import { prettyPlace } from "./labels";
describe("prettyPlace", () => {
  it("spaces out Valve place names like the Rust side", () => {
    expect(prettyPlace("TopofMid")).toBe("Top of Mid");
    expect(prettyPlace("CTSpawn")).toBe("CT Spawn");
    expect(prettyPlace("TRamp")).toBe("T Ramp");
    expect(prettyPlace("BombsiteA")).toBe("Bombsite A");
    expect(prettyPlace("SnipersNest")).toBe("Snipers Nest");
    expect(prettyPlace(null)).toBe("");
  });
});
