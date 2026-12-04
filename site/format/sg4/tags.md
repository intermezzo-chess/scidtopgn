---
title: "Tags and starting positions"
description: "The start of a record: its tags, its flags byte, and the starting position of a game that doesn't start from the standard one."
permalink: format/sg4/tags/index.html
eleventyNavigation:
    key: "Tags and starting positions"
    parent: "Game file (.sg4)"
    order: 2
---
```text
┌─────────────────────┬────┬───────┬───────────────────┬───────────────────┬───────────────┐
│ tags                │ 0  │ flags │ FEN and a NUL,    │ moves, NAGs, and  │ comments, a   │
│                     │ 1  │ 1     │ if flags bit 0    │ markers, ending 15│ NUL after each│
└─────────────────────┴────┴───────┴───────────────────┴───────────────────┴───────────────┘
```

A record has no padding between its parts, and each is read from the start, because the length of a part isn't stored.

## Tags

Each tag starts with a byte that is also its name's length or code:

| First byte | What follows |
| --- | --- |
| 0 | Nothing: the tags end |
| 1 to 240 | The name, of that many bytes, then the value's length (1 byte) and the value |
| 241 to 250 | The value's length and the value. The code stands for the name, below |
| 251 to 254 | Spare. SCID writes none, and skips a length and a value after one, but see below |
| 255 | An event date in 3 bytes, big-endian, as [packed in the index](/format/si4/dates/) (20 bits). SCID reads it but never writes it |

| Code | Name | | Code | Name |
| --- | --- | --- | --- | --- |
| 241 `f1` | `WhiteCountry` | | 246 `f6` | `Opening` |
| 242 `f2` | `BlackCountry` | | 247 `f7` | `Variation` |
| 243 `f3` | `Annotator` | | 248 `f8` | `Setup` |
| 244 `f4` | `PlyCount` | | 249 `f9` | `Source` |
| 245 `f5` | `EventDate`, as text | | 250 `fa` | `SetUp` |

A value is 0 to 255 bytes. Names and values aren't terminated, and no encoding is recorded. When SCID imports PGN, what the index holds isn't stored as a tag: the names, the date, the result, the ECO code, the event date, and each player's rating. Once a player has a rating other than 0, a further rating tag of theirs is stored as a tag, such as a `WhiteElo` after a `WhiteUSCF` ([`GetWhiteElo`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l457), [Player names and ratings](/compatibility/pgn/tags-and-text/#player-names-and-ratings)), as is any other tag, apart from `FEN`, `ScidFlags`, and, with `pgnscid`, `PlyCount`.

`tests/data/one.sg4`, offset 0:

```text
0a "WhiteTitle"  02 "GM"          a name of 10 bytes, a value of 2
0a "BlackTitle"  02 "GM"
f6               08 "Sicilian"    Opening
f7               2c "accelerated fianchetto, Gurgenidze variation"
0b "WhiteFideId" 08 "10200649"
0b "BlackFideId" 08 "10200010"
00                                end of the tags, at 0x7e
```

**SCID's behavior.** In SCID 4.26, reading a tag with a value of 255 bytes overruns a buffer. What happens is undefined: in the build the probe used, the tag's name was lost. Values up to 254 bytes are safe. SCID writes a longer value with a length that has wrapped around, and all its bytes. The bytes past that length are then read as more tags, so decoding fails, or succeeds with other tags. Its importers drop a value longer than 255 bytes before converting it to UTF-8, which can make it longer: from 200 Latin-1 `é`s, `pgnscid` wrote a record that SCID can't decode, and from another 254 bytes, which became 256, one that it decodes with an empty value and a tag that wasn't in the PGN. Decoding a spare code (251 to 254) with tags stored crashes SCID. SCID holds 40 tags, and checks this only with an assertion, which its normal build leaves out: reading a record with tags of 41 names, or importing a game with them, crashed the builds the probe used. A tag with the name of an earlier one replaces its value, so it doesn't count. Skipping tags, as its searches do, handles all three. scidtopgn reads every tag of such a record, but doesn't write one: storing a game with tags of more than 40 names fails, counting names as they are stored, cut to 240 bytes and once each.

## Flags and starting position

```text
  7  6  5  4  3    2              1           0
┌───────────────┬──────────────┬───────────┬──────────────────┐
│ 0             │ underpromo-  │ promotion │ has a FEN        │
│               │ tion         │           │                  │
└───────────────┴──────────────┴───────────┴──────────────────┘
```

The bits mean the same as [bits 0 to 2 of the index entry's flags](/format/si4/entries/#flags), where bit 0 can also be set without a starting position. SCID writes the other bits as 0, and ignores them.

If bit 0 is set, a FEN follows, ending with a NUL. It can be of the standard position: SCID sets the bit whenever a starting position was given ([`Game::SetStartFen`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l737)). SCID writes all six fields, and reads a FEN without its last fields too. If it isn't set, the game starts from the standard position.

| Rule | SCID vs. PC 4.26 | Evidence | scidtopgn |
| --- | --- | --- | --- |
| Record parts | [`Game::Encode`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4868), [`Game::Decode`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l5097) | Every probe game | [`encode_game`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/database.rs), [`decode`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/game.rs) |
| Which tags are stored | [`PgnParser::ExtractPgnTag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l312), [`AddIgnoredTag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnscid.cpp#l188) | `pgnscid` and `sc_base import` run on such tags | Differs: [`ScidFlags`, `PlyCount`](/compatibility/pgn/tags-and-text/#known-differences-outside-these-cases) |
| Tags | [`encodeTags`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4694), [`Game::DecodeTags`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4729), [`skipTags`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4774), [`commonTags`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4668) | Probes `tags`, `random`, `compactdate` | [`encode_tags`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/database.rs), [`decode_tags`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/game.rs) |
| 255-byte value | [`value`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4733) | Probe `tag255` | Differs: [reads it](/compatibility/#files-scid-refuses-or-misreads) |
| Spare codes | [`AddPgnTag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4753) | Probe `spare` | Differs: [drops the value](/compatibility/#files-scid-refuses-or-misreads) |
| Most tags | [`MAX_TAGS`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.h#l105), [`Game::AddPgnTag`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l763) | Probes `tags40`, `tags41`, `manytags` | [`encode_tags`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/database.rs), [`apply_tag`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/pgn.rs). Differs: [reads every tag](/compatibility/#files-scid-refuses-or-misreads) |
| Flags and FEN | [`flags`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l4879), [`gflags`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/game.cpp#l5113), [`Position::PrintFEN`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/position.cpp#l3013), [`Position::ReadFromFEN`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/position.cpp#l2850) | Probes `random`, `edge`, `flags8` | [`record_flags`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/database.rs), [`decode_start_position`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/game.rs). Differs: [FEN fields that don't fit the position are dropped](/compatibility/pgn/tags-and-text/#results-and-the-start-position) |
