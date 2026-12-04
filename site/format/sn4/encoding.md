---
title: "Text encoding and legacy names"
description: "Names are bytes: UTF-8, and Latin-1 or Windows-1252 written by other programs."
permalink: format/sn4/encoding/index.html
eleventyNavigation:
    key: "Text encoding and legacy names"
    parent: "Name file (.sn4)"
    order: 3
---
- A name is a sequence of 0 to 255 bytes. The file doesn't record or check an encoding.
- `pgnscid` and SCID's PGN import convert a game's text to UTF-8 if they detect another encoding in it. `sc_base import file` doesn't if the file starts with a UTF-8 byte order mark, and then stores the bytes as they are. SCID means to cut a name that is longer than 255 bytes after conversion to 255, inside a character if need be. So even SCID's files can hold a name that isn't valid UTF-8. Other programs can store other encodings, and one file can hold several. The `latin1` and `mixed` fixtures, written by the reference converter in `scid-cpp`, hold such names.
- In SCID 4.26 that cut isn't reliable: `NameBase::AddName` doesn't write a 0 after the 255 bytes, so the name goes on with whatever follows in memory. `pgnscid` cut names to 255 bytes, but a probe that filled the stack first got names of 257, whose length doesn't fit in its byte.
- Names are read as stored. Control characters are kept, and nothing is filtered or trimmed, so names that differ only by a control character or a space are different names.
- A name can be empty.
- SCID holds names as C strings, so a byte of 0 in a name ends it when SCID reads it. SCID never writes one.

How a program shows or converts bytes that aren't UTF-8 isn't part of the format. scidtopgn's rules are in [Names that aren't UTF-8](/compatibility/preservation/#names-that-aren-t-utf-8). How PGN tags become names, including trimming, is in [Player names and ratings](/compatibility/pgn/tags-and-text/#player-names-and-ratings).

| Rule | SCID vs. PC 4.26 | Evidence | scidtopgn |
| --- | --- | --- | --- |
| Bytes kept as stored | [`readString`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l218), [`writeString`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l303) | Probes `namecases`, `controls`, `latin1` and `mixed` fixtures | [`read_sn4`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/namebase.rs). Differs: [bytes that aren't UTF-8 are converted](/compatibility/#reading) |
| Conversion on import | [`PgnParser::Reset`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l72), [`CharDetector`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l1286), [`PgnParser::DoCharsetConversion`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l1350), [`PgnParser::ConvertToUTF8`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/pgnparse.cpp#l1310) | `pgnscid` run on Latin-1 names, one of which it cut inside a character; `sc_base import` run on one after a byte order mark | Differs: [read as Windows-1252](/compatibility/pgn/tags-and-text/#known-differences-outside-these-cases) |
| Length limit | [`strlen`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l374), [`truncated`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l379) | Probe `namecases`: 255 bytes; `AddName` called with 300 | [`stored_name`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/namebase.rs). Differs: [cuts reliably, and never inside a character](/compatibility/pgn/#general-differences) |
| NUL ends a name | [`nameStr`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l221) | A name with a NUL that scidtopgn wrote, read by SCID | Differs: [the whole name is read](/compatibility/#reading) |
