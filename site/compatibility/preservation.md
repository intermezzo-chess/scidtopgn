---
title: "Data preservation by operation"
description: "What each write keeps, changes, and removes in a database, and how each claim is checked."
permalink: compatibility/preservation/index.html
eleventyNavigation:
    key: "Data preservation by operation"
    parent: "Compatibility"
    order: 2
---
Import, append, update, delete, and merge are each a [scenario](/compatibility/testing/#scenarios) of the compatibility check. In each, SCID's own code must read every game and name of the database scidtopgn writes, and the scenario compares the database with one SCID wrote, as each section below says.

## Import into a new database

- **Matches SCID:** the files are byte-identical to those `pgnscid` writes from the same PGN, for every input of the compatibility check (`import` scenario), and for `long`, `accents`, `derived`, `twins`, and `stored` (`test_imports_match_scid_byte_for_byte`). `import --overwrite` replaces an existing database's files with the same result (`overwrite` scenario).
- **PGN differences:** where scidtopgn reads PGN differently from SCID, the games stored differ too, as [PGN import compared with SCID](/compatibility/pgn/) describes. The check leaves out the two fixtures with such games.

**SCID's source:** [`ParseGame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnscid.cpp#l191), [`Game::Encode`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4868), [`GFile::AddGame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/gfile.cpp#l265), [`NameBase::WriteNameFile`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l259).

## Append

`scidtopgn import` onto an existing database, and `Database::add_game`.

- **Kept:** the description, base type, auto-load game, custom flag names, and each game's flags, which SCID sets on the database before the append. Each existing game's index entry stays byte-identical (`append` scenario).
- **Changed:** the game count, and the name file, which gains the new names. A name's frequency goes up by its uses in the new games. scidtopgn counts existing references before the first write, as described below; SCID counts them when it opens a database, unless it is opened with `-fast`.
- **A frequency above 16,777,215** [doesn't fit](/format/sn4/header/). scidtopgn rejects a write whose final count exceeds it, as described below. SCID doesn't check: it stores the frequency and maximum modulo 16,777,216. Adding one game of a player against themselves to 8,388,607 such games left a name file SCID crashed opening; adding 32,769 instead left a readable file with frequency 65,536 instead of 16,842,752 ([#156](https://github.com/intermezzo-chess/scidtopgn/issues/156)).
- **Matches SCID:** the appended entries and the names match the database `pgnscid` writes from both PGN files (`append` scenario).

**SCID's source:** [`ParseGame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l1672) and [`sc_savegame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l8813), for SCID's own append; frequencies, [`fastOpen`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l1047) and [`recalcNameFrequencies`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l310), and their width, [`WriteHeader`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l74) and [`maxFrequency`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l289).

## Name frequencies and the storage limit

Ordinary writes initialize name counts from the index when needed. This
includes logically deleted games. Additions, copies and updates then reuse
and maintain those counts without recounting. Name compaction recounts all
references on each call. Game compaction recounts only retained games.
Reading or closing an unchanged database leaves its files alone. As with
SCID's normal open, stale stored counts do not prevent appending to a small
database (`test_cli_append_recounts_a_stale_frequency_at_the_limit`).

The name file stores at most **16,777,215** references to a name. Exactly
that count is valid. A player appearing as both White and Black contributes
two references, and names that become identical when converted to UTF-8
share a count. Adding, copying or updating a game that would exceed the limit
returns `NameFrequencyOverflow` before changing names or records. Updates
check the final count after removing the old game's references, so keeping
the same names at the limit succeeds. The writer also checks frequencies
and maxima before emitting any bytes; counts are never truncated to fit. Game
compaction includes pending changes and counts only retained games, so
pending deletions can bring an oversized normalized group within the limit
without first writing its intermediate counts.

A frequency overflow aborts a CLI import even with `--on-error skip` and
discards the whole batch, leaving an existing database's files unchanged.
Ordinary invalid PGN games still follow `--on-error`. Merge builds its output
separately and replaces an existing database only on success. This does not
repair databases already damaged by a truncated count, change the format,
or extend the existing guarantees for I/O failures or process interruption.

## Update

`Database::update_game`, which replaces a game and keeps its number. The CLI doesn't offer it.

- **Kept:** the game's number, the flags the user sets, the delete flag, and the custom flags (`test_update_game_keeps_user_flags_and_sets_the_start_flag` in `crates/scidtopgn/src/tests/test_database.rs`). Every other game's index entry stays byte-identical (`test_changes_keep_scids_other_entries`). The index header keeps the base type, auto-load game, description, and custom flag names (`test_compact_games_keeps_the_index_header` in `crates/scidtopgn/src/tests/test_compact.rs`, which updates a game after compacting). SCID reads the same header fields, and the same flags of the first three games, after an update as before it (`update-*` scenarios).
- **Changed:** the start, promotion, and underpromotion flags follow the new game, with the other fields derived from its moves (`test_update_game_sets_the_derived_fields` in `crates/scidtopgn/src/tests/test_database.rs`). The new record is added at the end of the game file. The old record stays there, unused, until the games are compacted. Names the old game used and the new one doesn't stay in the name file with their frequency lowered, to 0 if no game uses them, until the names are compacted, as SCID does ([#72](https://github.com/intermezzo-chess/scidtopgn/issues/72)). SCID's tree cache is deleted (see [Tree cache](#tree-cache)).
- **Matches SCID:** the games read back, the index entries, and the names match `pgnscid`'s database from the PGN with that game replaced, apart from game file offsets and unused names (`update-same-names`, `update-new-names`, `update-long`, and `update-twice` scenarios).

**SCID's source:** [`sc_game_save`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l9112), [`sc_savegame`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l8813) (which keeps user flags and lowers the old names' frequencies).

## Delete and undelete

`Database::delete_game` and `undelete_game`. The CLI doesn't offer them.

- **Kept:** the game's record and number, and every name and its true frequency, until the games are compacted (`test_delete_and_undelete_game`). Every other game's index entry stays byte-identical (`test_changes_keep_scids_other_entries`), and the name file keeps SCID's order (`test_delete_keeps_scids_name_order`).
- **Changed:** the game's delete flag; any stale stored name counts are recounted when writing, as described above.
- **Matches SCID:** deleting the first, middle, and last games gives files byte-identical to those SCID writes when it deletes the same games, and undeleting them gives back the original files (`delete` and `undelete` scenarios). SCID sets a description, base type, auto-load game, custom flag names, and flags on the first three games before the delete, and reads them back unchanged apart from the deleted games' delete flags.

**SCID's source:** [`sc_game_flag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l6901), [`SetFlag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.h#l392).

## Merge

`scidtopgn merge`, and `Database::copy_game`.

- **Kept:** each game's record and flags, copied as stored, including logically deleted games, and its index entry apart from its name IDs and game file offset (`test_copy_game_copies_the_record_and_entry_as_stored` and `test_copy_game_keeps_custom_and_user_flags`). A record SCID [can't read](/compatibility/#files-scid-refuses-or-misreads), such as one with tags of more than 40 names, is copied unchanged too. The sources don't change.
- **Changed:** names are rewritten as UTF-8, with new IDs and with frequencies that count the new database's games. The new database has no description and no custom flag names, as with SCID's `scmerge` (`test_cli_merge_gives_the_output_a_default_header`).
- **Matches SCID:** the entries, names, and games read back match `pgnscid`'s database from both PGN files (`merge` scenario).

**SCID's source:** [`mergeFile`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/scmerge.cpp#l63), [`Index::Init`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l822).

## Names that aren't UTF-8

Any write to a database with names that aren't UTF-8 rewrites every name as UTF-8, the encoding SCID vs. PC converts PGN to when it imports it. If a name was stored both ways, such as `Müller, Hans` once as Latin-1 and once as UTF-8, the two become one name, because SCID can't open a name file that holds the same name twice. The names then get new IDs, and every game keeps its names (`test_appending_writes_the_names_as_utf8` and `test_appending_merges_names_stored_two_ways` in `crates/scidtopgn/src/tests/test_names_not_utf8.rs`). SCID reads the result after an append, a delete, and an update, and the delete and the update keep the header fields and flags SCID set (`append`, `delete`, and `update` scenarios on `latin1` and `mixed`).

**SCID's source:** [`NameBase::ReadNameFile`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l149), which keeps the bytes; [`StrTree<C>::AddLast`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/strtree.h#l485), which refuses the same name twice.

## Tree cache

SCID keeps a database's opening tree statistics in a tree cache file, `.stc`, and uses it as long as the database has the same number of games. scidtopgn deletes it when a write could leave the same number of games with different moves, as SCID does when it saves a game ([#108](https://github.com/intermezzo-chess/scidtopgn/issues/108)).

| Write | Tree cache | Checked by |
| --- | --- | --- |
| Update | Deleted | `test_writing_an_updated_game_deletes_the_tree_cache`; `update-*` scenarios |
| Compacting games | Deleted | `test_compact_games_deletes_the_tree_cache` |
| `import --overwrite`, `Database::create` | Deleted | `test_cli_import_removes_the_tree_cache_only_when_it_overwrites`, `test_create_deletes_the_tree_cache` |
| `merge` replacing a database | Deleted | `test_cli_merge_replaces_an_existing_database_only_with_overwrite` |
| Append, delete, undelete, copying a game | Kept | `test_other_changes_keep_the_tree_cache`, `test_cli_import_removes_the_tree_cache_only_when_it_overwrites` |
| Deleting twins, compacting names | Kept | `test_keeps_the_tree_cache` in `crates/scidtopgn/src/tests/test_twins.rs`, `test_compact_games_deletes_the_tree_cache` |

**SCID's source:** [`TreeCache::ReadFile`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tree.cpp#l334), [`numGames`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l15131) (the check of the number of games), [`removeFile`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l9159) (when a game is saved). These were read, and the cache's use by SCID is checked by the `update-*` scenarios.

## If a write fails

scidtopgn writes a changed database's index and name files beside it, and replaces the originals only once both are complete. If writing fails, for example because the disk is full, the database reads the same games as before. The exception is a failure while the files are swapped in, if a file then can't be moved back either: a file of the database can be missing, and the originals are kept beside it. The new games' records may stay at the end of the game file as unused bytes. See [Deliberate differences](/compatibility/differences/#deliberate-differences) for the limits.

**SCID's source:** [`sc_game_save`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l9112), [`Index::WriteHeader`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l910), [`NameBase::WriteNameFile`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l259), which write in place.

## Using a database with SCID

Don't write to a database with scidtopgn while SCID vs. PC has it open. SCID reads the index and names into memory when it opens a database, so it doesn't see changes made after that, and changes it writes later can overwrite them. scidtopgn doesn't detect that SCID has the database open. This is untested.

**SCID's source:** [`sc_base_open`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/tkscid.cpp#l938) and [`Index::ReadEntireFile`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/index.cpp#l1071), which read the index and names into memory.
