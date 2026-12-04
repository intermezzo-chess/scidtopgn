---
title: "Working safely with database files"
description: "The three files of a database, backups, read-only and writable access, what replacing a database does, and where the guarantees of a write end."
permalink: getting-started/safety/index.html
eleventyNavigation:
    key: "Working safely with database files"
    parent: "Getting started"
    order: 4
---
A database is three files that share a path without the extension: the index file (`mydb.si4`), the name file (`mydb.sn4`), and the game file (`mydb.sg4`). SCID vs. PC may also keep a tree cache (`mydb.stc`) beside them. Commands and library functions take the shared path, `mydb`, and treat the files as one database, so copy, move, or back up all of them together.

## Make a copy first

Commands that only read a database never change it: export, `info`, and `validate`, and `merge`'s sources. Import and `merge --overwrite` change or replace a database, and so does the library's `Database` when it writes. Before trying them on a database you want to keep, copy its files, or try them on a copy, as the examples on this site do with the repository's [test fixtures](https://github.com/intermezzo-chess/scidtopgn/tree/main/tests/data).

**Don't write to a database while SCID vs. PC, or any other program, has it open.** scidtopgn doesn't lock the files, and the other program would keep using what it read before. When scidtopgn reads a database, it reads the files as they are on disk, without changes another program hasn't saved yet.

## Read-only and writable access

- **Reading.** Export, `info`, and `validate`, and `merge` for its sources, open a database for reading only, so its files needn't be writable. In the library, [`Database::open_read_only`](/api/scidtopgn/struct.Database.html#method.open_read_only) does the same, and anything that would change the database returns `Error::ReadOnly`.
- **Writing.** Appending games, with `import` or [`Database::open`](/api/scidtopgn/struct.Database.html#method.open), needs the database's directory to be writable, because the new name and index files are written there before they replace the old ones. A read-only or symbolically linked `.si4` or `.sn4` file makes the write fail.

## Creating and replacing a database

- `scidtopgn import` creates a database if there is none at the path, and **appends** to one that exists. Running the same import twice imports its games twice.
- `scidtopgn import --overwrite` and `scidtopgn merge --overwrite` **replace** a database that exists. The old games are gone afterwards, unless you kept a copy. The new files keep the old files' permissions, so a read-only file is replaced by a read-only one. SCID's tree cache is removed, because it would be out of date.
- In the library, [`Database::create`](/api/scidtopgn/struct.Database.html#method.create) replaces the files of any database already at the path, and removes its tree cache.
- `merge` refuses to write over a database unless it is given `--overwrite`, and never writes over one of its sources.

## Where the guarantees of a write end

When scidtopgn writes a database, it writes the new name and index files in a temporary directory beside it, and replaces the old files only once both are complete. If that fails, for example because the disk is full, the database reads the same games as before. Games added to the game file before the failure stay there as unused bytes, which SCID's Compact games command removes.

This has some limits:

- The new files need disk space alongside the old ones, and the database's directory must be writable, even if its files are.
- Replacing the files breaks hard links to them. The new files keep the old files' permissions, but not their owner, access control lists, or extended attributes.
- A killed process can leave a directory named `.scidtopgn-compact-*` beside the database. If it holds no `old.*` files, it can be removed. If it does, they are the original files, and a database file can be missing: move them back over the database's files to open the database as it was.
- Nothing is synced to disk, so this doesn't protect against a power loss, or against other programs writing to the database at the same time.

[Import PGN and append games](/cli/import/) and [Save, discard, and close](/library/save/) give the details for the command and the library, and [Data preservation by operation](/compatibility/preservation/) says what each write keeps.
