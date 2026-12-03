---
default: patch
---

# Compaction of names refuses read-only and linked files

`Database::compact_names` now refuses a read-only or symbolically linked
`.si4` or `.sn4` file with an error before writing anything, as
`Database::flush` and `Database::compact_games` already do, instead of
replacing the file. The game file isn't checked: `compact_names` doesn't
replace it, and a read-only one is refused when the database is opened.
