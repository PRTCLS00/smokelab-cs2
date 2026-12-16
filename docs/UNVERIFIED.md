# Remaining unverified lineups

As of 2026-12-16 the shipped database contains **0 lineups**, so there are no unverified lineups to list yet.

That's deliberate: SmokeLab only stores lineups backed by real sources. The pipeline that fills this list:

1. **Phase 2 (demo parser, Mirage first):** every grenade found in a downloaded pro demo becomes a
   `Seen in pro demo` entry with player, team, match, round and the exact setpos/setang.
2. **You verify:** paste the setpos/setang on a private server, throw it, capture screenshots in SmokeLab,
   and press "I verified it in-game".

The app always shows the live list: Utility Library → status filter "Seen in pro demos only", and the
coverage report (Updates → Database coverage, or `cargo run --example coverage_report <db>`).
