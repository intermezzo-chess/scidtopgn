---
default: patch
---

# Report what makes SCID refuse a database or a game in `validate`

`scidtopgn validate` now also reports what makes SCID vs. PC 4.26 refuse a database or a game that scidtopgn reads: names out of order or stored twice (`player names "Ab" and "Aa" are out of order, so SCID can't open the database`), a game's name ID that no name has, and a game's record that crosses a 131,072-byte block. Each counts toward exit status 1. A name that starts with a lower byte than the one before it, which SCID opens but can fail to find, is a warning only. Names are compared as SCID compares their stored bytes, as signed numbers on every platform, so a name stored once as Latin-1 and once as UTF-8 isn't reported. The final line now also counts name problems, as `5 games checked, 1 damaged, 0 name problems`.

The library adds `Database::name_order_problems` and `Database::game_problems`, which return `NameOrderProblem` and `GameProblem`.
