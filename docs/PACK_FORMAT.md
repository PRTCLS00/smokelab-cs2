# Lineup pack format (v1)

A pack is a folder:

```
my-pack/
  smokelab-pack.json
  media/
    3f…a1.png
```

```jsonc
{
  "format": "smokelab-pack",
  "version": 1,
  "name": "My lineups",
  "createdAt": "2026-12-16T03:00:00Z",
  "destinations": [{ "mapId": "ancient", "name": "…", "area": "Mid", "description": null }],
  "spawns": [{ "mapId": "ancient", "side": "T", "spawnNumber": 3, "posX": 0, "posY": 0, "posZ": 0 }],
  "lineups": [{
    "uuid": "stable-id",
    "mapId": "ancient", "side": "T", "grenade": "smoke",
    "title": "…", "destination": "…", "spawnNumber": 3, "isInstant": true,
    "throwTechnique": "jump_throw", "movement": "…", "difficulty": 2,
    "setpos": "setpos x y z", "setang": "setang pitch yaw 0",
    "status": "verified",          // observed | recreated | verified
    "verifiedAt": "2026-12-15",
    "categories": ["standard"],
    "sources": [{ "kind": "video", "url": "…", "title": "…", "author": "…", "license": "…" }],
    "media": [{ "kind": "aim", "file": "media/3f…a1.png", "attribution": "…", "license": "…" }],
    "updatedAt": "2026-12-15T10:00:00Z"
  }],
  "observations": [{ "mapId": "mirage", "grenade": "smoke", "player": "…", "team": "…",
                     "tournament": "…", "matchDate": "2026-11-30", "roundNumber": 4,
                     "demoSha256": "…", "tick": 12345, "lineupUuid": "stable-id" }]
}
```

Import rules:
- Same `uuid`: updated only if the pack's `updatedAt` is newer; your progress, notes and favorites are kept.
- New `uuid` but the same map, grenade, throw position (within 4 units) and angles (within 0.5°): skipped as a duplicate.
- Media paths must be relative inside the pack folder. Pack lineups marked `verified` are shown as verified by the community.
