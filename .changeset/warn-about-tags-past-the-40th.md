---
default: patch
---

# Warn about tags past a game's 40th name, and don't store a game with more

A game holds tags of at most 40 names besides those with fields of their own, as in SCID, which crashes at a 41st. These tags were dropped without a warning, both on import and when a game record was read.

- Import still drops each tag with a 41st or later name, and now warns about it with the new `PgnWarningKind::TooManyTags { name }`. A tag with one of the first 40 names still replaces its value, without a warning.
- Reading a record with tags of more than 40 names keeps them all, so export writes every one.
- `Database::add_game` and `Database::update_game` return the new `Error::TooManyTags { count, max }` for a game whose `Game::tags` has more than 40 names, counted as they are stored, and leave the database unchanged.
- `Game::add_tag` no longer drops a tag past the 40th.

`validate`, `Database::copy_game`, and `merge` don't change: they don't report or alter such a record.
