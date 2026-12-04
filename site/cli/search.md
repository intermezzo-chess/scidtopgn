---
title: "Search games by their headers"
description: "Export or count only the games whose names, date, result, ratings, ECO code, length, or flags match, as SCID's header search selects them."
permalink: cli/search/index.html
eleventyNavigation:
    key: "Search games by their headers"
    parent: "CLI"
    order: 2
---
The search options are options of [export](/cli/export/), with or without the `export` subcommand:

```text
scidtopgn [export] DATABASE [SEARCH OPTIONS] [-o FILE | --count] [--games LIST]
```

The search options export only the games that match every option given, as SCID vs. PC's header search (`sc_search header`) selects them. They read only the index and name files, not the games. Combined with `--games`, a game must match both. Logically deleted games are still skipped, but `--count` counts them, as SCID does, unless `--flag deleted=no` is given. Like SCID, a search never matches a game longer than 999 half-moves unless `--length` allows it.

A range is `FROM..TO`, and either end can be left out, as in `2500..` or `..1999`. A single value, such as `--eco C42`, is both ends.

## Search options

| Argument | Value | Description |
|----------|-------|-------------|
| `--white`, `--black`, `--event`, `--site`, `--round` | text | The name contains the text, ignoring ASCII case and every space, so `carl sen` matches `Carlsen, Magnus`. Text that ends with a space matches nothing, as in SCID. In double quotes, such as `'"Carlsen*"'`, the whole name must match the text as a pattern, with case: `*` matches any characters, `?` one character, `[a-z]` one of a set, and `\` makes the next character literal. A character is a Unicode character, as in Tcl 8.6.13, so `?` matches an emoji. SCID built with Tcl 8.5 counts each byte of an emoji as a character |
| `--date` | `FROM..TO` | Dates are `YYYY`, `YYYY.MM`, or `YYYY.MM.DD`. A shorter end date means the end of that year or month, so `2023..2023` is all of 2023. Unknown parts of a game's date come first: `2023.??.??` is before `2023.01.01` |
| `--result` | list | Results separated by commas: `1-0`, `1/2-1/2`, `0-1`, and `*` |
| `--white-elo`, `--black-elo` | `MIN..MAX` | A player's rating, up to 4000. A player without one in a game counts with their highest rating in any game of the database, deleted or not, or 0, as in SCID |
| `--elo-diff` | `MIN..MAX` | White's rating minus Black's, such as `-100..100` |
| `--eco` | `FROM..TO` | ECO codes such as `B20` or SCID's extended `B20a1`. The end includes its extensions, so `B07` means up to `B07z4`. Games with no ECO code match too, as in SCID |
| `--eco-missing` | `include`, `exclude` | Whether games with no ECO code match. Default: `include` |
| `--length` | `MIN..MAX` | Half-moves in the main line. SCID stores at most 1,023, and a longer game's count modulo 1,024. Default: `0..999` |
| `--to-move` | `white`, `black` | The side to move at the end of the game, from whether the number of half-moves is even or odd, as SCID decides it. A game from a position with Black to move counts the other way round |
| `--ignore-colors` | - | A game also matches with White and Black swapped: their names, ratings, and wins, the side to move, and the sign of the rating difference |
| `--flag` | `FLAG=yes`, `FLAG=no` | A game has the flag, or doesn't. Can be given once per flag. Flags: `non-standard-start`, `promotions`, `underpromotions`, `comments`, `variations`, `annotations`, `deleted`, `white-opening`, `black-opening`, `middlegame`, `endgame`, `novelty`, `pawn-structure`, `tactics`, `kingside`, `queenside`, `brilliancy`, `blunder`, `user`, and `custom1` to `custom6`. Promotions count only in the main line |

```bash
scidtopgn mydb --white '"Carlsen, M*"' --result 1-0 --ignore-colors  # Carlsen's wins
scidtopgn mydb --date 2020.. --white-elo 2700.. --black-elo 2700..   # top games since 2020
scidtopgn mydb --eco C42 --eco-missing exclude --flag comments=yes   # annotated Petroffs
scidtopgn mydb --flag deleted=yes --count                            # how many games are deleted
```

Databases written by scidtopgn 0.1.0 store a length of 0, and no promotion, comment, variation, or annotation flags, for each game it added, so those options treat such games as empty until they are written again.

## Examples

The `search` fixture, one of the repository's [test fixtures](https://github.com/intermezzo-chess/scidtopgn/tree/main/tests/data), has 24 games, 2 of them logically deleted. Plain text matches part of a name, and a pattern in double quotes the whole name, with case:

```console
$ scidtopgn search --white carlsen --count
3 games
$ scidtopgn search --white '"Carlsen*"' --count
3 games
$ scidtopgn search --white '"carlsen*"' --count
0 games
```

With `--ignore-colors`, Carlsen's wins as Black match too:

```console
$ scidtopgn search --white carlsen --result 1-0 --ignore-colors | grep -E '^\[(White|Black|Result) '
[White "Carlsen, Magnus"]
[Black "Caruana, Fabiano"]
[Result "1-0"]
[White "Caruana, Fabiano"]
[Black "Carlsen, Magnus"]
[Result "0-1"]
[White "Nepomniachtchi, Ian"]
[Black "Carlsen, Magnus"]
[Result "0-1"]
```

Games with no ECO code match an ECO range unless `--eco-missing exclude` is given, and `--count` counts deleted games:

```console
$ scidtopgn search --eco C42 --count
7 games
$ scidtopgn search --eco C42 --eco-missing exclude --count
2 games
$ scidtopgn search --flag deleted=yes --count
2 games
```

## How a search selects games

A search reads each game's index entry and its names, never its record in the game file, so it is fast even for millions of games, and it works when some records are damaged. The game length, side to move, and promotion, comment, variation, and annotation flags it compares are those the index stores. [Search fields and derived game metadata](/format/si4/search-fields/) describes them, and [Inspect database information](/cli/info/) the other commands that read only the index and names.

A search compares a name with SCID's rules, not with the names' text as Unicode: case is ignored only for ASCII letters, so `müller` doesn't match `MÜLLER, Karl`. A game whose index entry refers to a name that the name file lacks makes the search fail with an error, if that name is one the search compares.

The library's [`Database::search_header`](/api/scidtopgn/struct.Database.html#method.search_header) does the same search; see [Search game headers](/library/search/).
