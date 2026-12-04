---
default: patch
---

# Warn about a tag value of 255 bytes, which SCID vs. PC 4.26 can misread

SCID vs. PC 4.26 overruns a buffer when it reads a tag value of exactly 255 bytes back, and can lose the tag's name. The format allows such a value, and SCID's own importer writes it, so scidtopgn still stores it, and the database files don't change.

- Import now warns about it with the new `PgnWarningKind::TagValueScidMisreads { name }`, for each tag line that sets such a value, even one a later tag with the same name replaces. Values stored as names or in the index, such as `Event` and `White`, don't give it.
- `Database::add_game` and `Database::update_game` still store such a value without a warning.

Reading, export, `validate`, `Database::copy_game`, and `merge` don't change.
