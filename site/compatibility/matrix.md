---
title: "Compatibility matrix"
description: "Each capability, operation, and format scidtopgn handles, compared with SCID vs. PC 4.26: where it is available, how it compares, what it keeps, and what checks it."
permalink: compatibility/matrix/index.html
eleventyNavigation:
    key: "Compatibility matrix"
    parent: "Compatibility"
    order: 1
---
This matrix summarizes the other compatibility pages. Each row names the reference it is compared with, where scidtopgn offers it, how it compares, and what checks the claim. The linked sections give the details and the reasons.

**Reference.** Unless a row says otherwise, the reference is SCID vs. PC 4.26, built from source by the [compatibility check](/compatibility/testing/#the-compatibility-check), with its `pgnscid` converter and its `tcscid` Tcl shell. Other releases of SCID vs. PC, the original SCID, and other programs aren't tested.

**Result categories:**

- **Byte-identical:** for the inputs named, scidtopgn writes the same bytes as SCID. This holds for those inputs, not for every PGN: where scidtopgn reads PGN differently on purpose, the bytes differ.
- **Equivalent behavior:** the result is the same as SCID's by the measure named, such as the games SCID reads back, or the games a search selects, but not necessarily the same bytes.
- **Deliberately different:** scidtopgn differs from SCID on purpose, for the reason linked.
- **Untested:** no test or scenario checks the claim.
- **Unsupported:** scidtopgn doesn't offer it.

**Evidence** names a `compat/run` [scenario](/compatibility/testing/#scenarios), a test in the repository, or a [fixture](https://github.com/intermezzo-chess/scidtopgn/tree/main/tests/data). Tests run on every pull request, and the compatibility check on every pull request and release.

## Formats and programs

| Capability | Reference | CLI | Library | Result | What holds, and limits | Evidence |
|------------|-----------|-----|---------|--------|------------------------|----------|
| `.si4`, `.sn4`, `.sg4` with index version 400, as SCID vs. PC 4.26 writes | SCID vs. PC 4.26 | Every command | `Database` | Equivalent behavior | Read and written; see the rows below | Every scenario; fixtures in `tests/data` |
| Other SCID vs. PC 4.x releases | Not tested | Every command | `Database` | Untested | Their databases have index version 400 and are likely read, but no release other than 4.26 is checked | None |
| Original SCID, index version 400 | Not tested | Every command | `Database` | Untested | Opened if the index version is 400 | None |
| Other index versions, such as 300 | SCID vs. PC 4.26 opens only version 400 | Rejected | `Error::UnsupportedVersion` | Unsupported | Opening fails with an error naming both versions ([#107](https://github.com/intermezzo-chess/scidtopgn/issues/107)) | `test_open_rejects_other_versions`, `test_unsupported_version_names_both_versions`, `test_cli_rejects_other_versions` |
| SCID 5's `.si5` format, and other formats | - | - | - | Unsupported | Can't be opened | None |

[Supported format](/compatibility/#supported-format) gives the details.

## Reading databases SCID writes

| Capability | Reference | CLI | Library | Result | What holds, and limits | Evidence |
|------------|-----------|-----|---------|--------|------------------------|----------|
| Games, index fields, and names | `pgnscid` | `export`, `info`, `validate` | `get_game`, `games`, `get_entry` | Equivalent behavior | Every game reads back as SCID wrote it | `test_imports_match_scid_byte_for_byte`, `test_index_derived_fields_match_scid`, `test_scid_to_pgn_to_scid`; fixtures `long`, `accents`, `derived`, `twins`, `search`, `stored` |
| Variations, comments, NAGs, and non-standard starts | `pgnscid` | `export` | `get_game` | Equivalent behavior | Read where SCID stored them | `test_reads_scid_written_variations_and_setups`, `test_reads_scid_written_annotations`; fixtures `annotated`, `edge` |
| Records over 64 KiB, up to 131,071 bytes | `pgnscid` | `export` | `get_game` | Equivalent behavior | The 72,015-byte game of `long` reads back as its PGN | `test_reads_a_scid_written_record_longer_than_64_kib` |
| Empty databases | `pgnscid` | Every command | `Database` | Equivalent behavior | A database with no games opens, and the empty input passes `reference` to `merge` | Scenarios `reference` to `merge` with the empty input; `test_create_without_games_opens_empty`, `test_cli_merge_copies_from_empty_sources` |
| Names that aren't UTF-8 | The C++ reference converter | Every command | `converted_names` | Deliberately different | Read as Windows-1252, with a warning per name. SCID vs. PC keeps the bytes | `test_reading_converts_names_that_arent_utf8`, `test_cli_reads_names_that_arent_utf8`; fixtures `latin1`, `mixed` |
| Control characters in names | SCID vs. PC 4.26 | Every command | `Database` | Equivalent behavior | Names read as stored, and not trimmed ([#142](https://github.com/intermezzo-chess/scidtopgn/issues/142)) | `test_read_keeps_control_characters_in_names`; fixture `controls` in every scenario |
| Files SCID refuses or misreads | SCID vs. PC 4.26 | `validate` reports them | `name_order_problems`, `game_problems` | Deliberately different | scidtopgn reads records across blocks, tags of more than 40 names, names out of order, and missing name IDs; it refuses illegal moves SCID plays | Tests in [Files SCID refuses or misreads](/compatibility/#files-scid-refuses-or-misreads); the [format audit's probes](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/SCID_FORMAT_AUDIT.md#results-damaged-files) for SCID's side |

[Reading](/compatibility/#reading) gives the details.

## Writing databases SCID reads

Every database a scenario writes must also be read by the reference converter with no warnings, pass `scid-dump` and `scidtopgn validate`, and open in `tcscid`.

| Operation | Reference | CLI | Library | Result | What holds, and limits | Evidence |
|-----------|-----------|-----|---------|--------|------------------------|----------|
| Import into a new database | `pgnscid` | `import` | `create`, `add_game` | Byte-identical | Files byte-identical to `pgnscid`'s for each input of the check, with the same board and tree searches. PGN that scidtopgn reads differently on purpose gives different bytes | `import` scenario; `test_imports_match_scid_byte_for_byte` |
| Overwrite | `pgnscid` | `import --overwrite` | `create` | Byte-identical | As for import. The new files keep the old files' permissions | `overwrite` scenario; `test_cli_overwrite_keeps_the_files_permissions` |
| Append: existing entries and header | SCID vs. PC 4.26 sets the header and flags | `import` | `open`, `add_game` | Byte-identical | Existing index entries byte-identical; description, base type, auto-load game, custom flag names, and flags kept | `append` scenario |
| Append: new entries and names | `pgnscid` from both PGN files | `import` | `open`, `add_game` | Equivalent behavior | Appended entries and names match, with the same searches | `append` scenario |
| Update | `pgnscid` with the game replaced, SCID's header and flags | Not offered | `update_game` | Equivalent behavior | Games, entries, and names match, apart from game file offsets and unused names; number, user flags, and header kept; old names stay until compacted, as in SCID ([#72](https://github.com/intermezzo-chess/scidtopgn/issues/72)) | `update-same-names`, `update-new-names`, `update-long`, `update-twice` scenarios; `test_update_game_keeps_user_flags_and_sets_the_start_flag`, `test_changes_keep_scids_other_entries` |
| Delete | SCID vs. PC 4.26 deleting the same games | Not offered | `delete_game` | Byte-identical | Files byte-identical to SCID's after deleting the first, middle, and last games; header and other flags kept | `delete` scenario; `test_delete_and_undelete_game` |
| Undelete | The database before the delete | Not offered | `undelete_game` | Byte-identical | Files byte-identical to those before the delete | `undelete` scenario |
| Merge and copy | `pgnscid` from both PGN files | `merge` | `copy_game` | Equivalent behavior | Entries, names, and games match; records and flags copied as stored, deleted games included; no description or custom flag names, as with `scmerge` | `merge` scenario; `test_copy_game_copies_the_record_and_entry_as_stored`, `test_cli_merge_gives_the_output_a_default_header` |
| Writes to databases with names that aren't UTF-8 | SCID vs. PC 4.26 reading the result | `import` | Every write | Deliberately different | Names rewritten as UTF-8, and names stored both ways merged with new IDs ([#49](https://github.com/intermezzo-chess/scidtopgn/issues/49)); SCID reads the result | `append`, `delete`, `update` scenarios on `latin1` and `mixed`; `test_appending_merges_names_stored_two_ways` |
| Name frequencies | SCID vs. PC 4.26 | `import`, `merge` | Every write | Deliberately different | Counted from the index, deleted games included; a count above 16,777,215 is refused, where SCID stores it modulo 2^24 ([#156](https://github.com/intermezzo-chess/scidtopgn/issues/156)) | `test_cli_append_recounts_a_stale_frequency_at_the_limit`; scenarios check frequencies with `scid-dump` |
| Name order | SCID vs. PC 4.26 | Every write | Every write | Equivalent behavior | Names written in SCID's order, as signed bytes | `test_delete_keeps_scids_name_order`; `scid-dump` in every scenario |
| Compact games | SCID's Compact games | Not offered | `compact_games` | Equivalent behavior, partly untested | Deleted games and unused records removed and games renumbered, as in SCID; compacting a SCID-written database with nothing to remove changes no byte. SCID reading a database compacted with games removed is untested | `test_compacting_a_database_scid_wrote_changes_nothing`, `test_compact_games_removes_deleted_games`, `test_compact_games_keeps_the_index_header` |
| Compact names | SCID's Compact names | Not offered | `compact_names` | Equivalent behavior, partly untested | Unused names removed and the rest renumbered; names of deleted games kept, as in SCID. SCID reading the result is untested | `test_compacting_a_database_scid_wrote_changes_nothing`, `test_compact_names_drops_names_no_game_uses`, `test_compact_names_keeps_names_of_deleted_games` |
| Delete twins | SCID vs. PC 4.26's `sc_base duplicates`, recorded by `tests/data/twins.tcl` | Not offered | `delete_twins` | Equivalent behavior | Deletes the games SCID deletes, with each set of options recorded; only delete flags and copied ratings change. SCID reading the result is untested | `test_deletes_the_games_scid_deletes`, `test_changes_only_delete_flags`; fixture `twins` |

[Data preservation by operation](/compatibility/preservation/) gives what each write keeps, changes, and removes.

## Index fields and game content

| Capability | Reference | CLI | Library | Result | What holds, and limits | Evidence |
|------------|-----------|-----|---------|--------|------------------------|----------|
| Derived index fields: length, home pawns, flags, counts | `pgnscid` | `import` | `add_game`, `update_game` | Byte-identical | Derived from the moves as SCID derives them, for the inputs of the check. Version 0.1.0 stored them as 0 | `test_index_derived_fields_match_scid`; `self-check` scenario; `import` scenario |
| Event dates | SCID vs. PC 4.26 | `import` | `add_game` | Equivalent behavior | Stored only within 3 years of the game's year, as in SCID ([#75](https://github.com/intermezzo-chess/scidtopgn/issues/75)) | `test_event_date_is_stored_only_in_the_index` |
| Variations | SCID vs. PC 4.26 | `import`, `export` | `Game` | Deliberately different | At most 100 levels deep and 255 per move ([#4](https://github.com/intermezzo-chess/scidtopgn/issues/4)) | Tests in [Deliberate differences](/compatibility/differences/#deliberate-differences) |
| NAGs, tags, records, and years | SCID vs. PC 4.26 | `import` | `add_game` | Equivalent behavior | At most 7 NAGs a move, 255-byte tag values, 40 other tag names, 131,071-byte records, and years up to 2047, as in SCID | Tests in [Limits shared with SCID](/compatibility/differences/#limits-shared-with-scid) |
| Tag values of exactly 255 bytes | SCID vs. PC 4.26 | `import` warns | Stored without a warning | Equivalent behavior | Stored as SCID stores them, though SCID misreads them ([#150](https://github.com/intermezzo-chess/scidtopgn/issues/150)) | `test_tag_values_up_to_255_bytes_round_trip` |
| Empty tag names | SCID vs. PC 4.26 | - | `Error::EmptyTagName` | Deliberately different | Refused, because a length of 0 ends a record's tags ([#169](https://github.com/intermezzo-chess/scidtopgn/issues/169)) | `test_add_game_rejects_an_empty_tag_name` |

## PGN

| Capability | Reference | CLI | Library | Result | What holds, and limits | Evidence |
|------------|-----------|-----|---------|--------|------------------------|----------|
| PGN import | SCID vs. PC 4.26's parser, through `pgn_probe` | `import` | `PgnParser`, `parse_pgn` | Deliberately different, case by case | Each case of notation is compared, with its reason | [PGN compatibility](/compatibility/pgn/) and its [tests](/compatibility/testing/#pgn-import-tests); fixture `notation` |
| PGN export | The reference converter, with SCID's `Game::WritePGN` | `export` | `Game::to_pgn` | Deliberately different | A layout close to the PGN standard's export format; NAGs as symbols only when both programs read them back ([#45](https://github.com/intermezzo-chess/scidtopgn/issues/45)) | [Export behavior and round trips](/compatibility/pgn/export/); `test_five_export_matches_fixture` |
| Round trips through PGN | scidtopgn itself | `export`, then `import` | `to_pgn`, then `PgnParser` | Equivalent behavior, with listed losses | Games come back apart from the losses listed | `test_pgn_round_trip_keeps_the_game_state`, `test_scid_to_pgn_to_scid`, `test_pgn_to_scid_to_pgn` |

## Header search

| Capability | Reference | CLI | Library | Result | What holds, and limits | Evidence |
|------------|-----------|-----|---------|--------|------------------------|----------|
| Header search | SCID vs. PC 4.26's `sc_search header`, recorded by `tests/data/search.tcl` | Search options of `export` | `search_header` | Equivalent behavior | Selects the games SCID selects, for each set of options recorded, reading only the index and names | `selects_the_games_scid_selects`, `selects_the_games_scid_selects_by_flag`, `reads_no_game_records`; fixture `search` |
| Patterns with characters above U+FFFF | Tcl 8.6.13 | Search options | `HeaderSearch` | Deliberately different from SCID built with Tcl 8.5 | `?` matches one Unicode character. SCID built with Tcl 8.5 or an early 8.6 counts each byte | `matches_patterns_as_tcl` |

## Caches, failures, and other programs

| Capability | Reference | CLI | Library | Result | What holds, and limits | Evidence |
|------------|-----------|-----|---------|--------|------------------------|----------|
| Tree cache (`.stc`) | SCID vs. PC 4.26 | `import --overwrite`, `merge` | Every write | Equivalent behavior | Deleted when a write could leave the same number of games with other moves, as SCID does ([#108](https://github.com/intermezzo-chess/scidtopgn/issues/108)) | `update-*` scenarios; tests in [Tree cache](/compatibility/preservation/#tree-cache) |
| A write that fails | SCID vs. PC 4.26 writes in place | Every write | `flush`, `close`, compaction | Deliberately different | The database reads as before, apart from a failed swap; not against a power loss ([#110](https://github.com/intermezzo-chess/scidtopgn/issues/110)) | `test_flush_refuses_a_read_only_name_or_index_file`, `test_flush_keeps_the_files_permissions`; [If a write fails](/compatibility/preservation/#if-a-write-fails) |
| Another program writing at the same time | - | - | - | Unsupported, untested | Files aren't locked. Don't write while SCID vs. PC has the database open | None: [Using a database with SCID](/compatibility/preservation/#using-a-database-with-scid) |

## Not provided

SCID's application features aren't part of scidtopgn: the GUI, board and material search, opening tree statistics, ECO classification, sorting, editing or correcting names, and spellchecking. Header search and twin deletion are the exceptions, so that games can be exported or deleted. See [Out of scope](/compatibility/#out-of-scope).
