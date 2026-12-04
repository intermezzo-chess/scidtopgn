---
title: "Sources and verification"
description: "The SCID vs. PC source these pages cite, how each rule was checked, and what isn't resolved."
permalink: format/sources/index.html
eleventyNavigation:
    key: "Sources and verification"
    parent: "SCID database format"
    order: 7
---
**Sources.** Links go to SCID vs. PC's source at Subversion revision 3570 on SourceForge. All 84 `.cpp` and `.h` files in its `src` directory are byte-identical to those of `scid_vs_pc-4.26.tgz`, whose SHA-256 is `386eda599c058c3da9fef64de2f5248d51204e00715b94babeb09976c36afa87`, the one [`compat/build-scidvspc`](https://github.com/intermezzo-chess/scidtopgn/blob/main/compat/build-scidvspc) builds. scidtopgn links name the function or type that implements the rule.

**Evidence.** Two programs print what they decode from a database, and their output is compared: each entry's fields, each name, and each game's tags, flags, moves, and comments. They don't print every bit: both leave out the unused [bit 6 of entry byte 6](/format/si4/entries/#record-length-and-custom-flags), and print a rating above 4,000 as 4,000. Where SCID keeps one of two tags with the same name, the second probe prints both.

- [`format_probe.cpp`](https://github.com/intermezzo-chess/scidtopgn/blob/main/scid-cpp/tools/format_probe.cpp) reads it with SCID 4.26's own code.
- [`format_probe.py`](https://github.com/intermezzo-chess/scidtopgn/blob/main/scid-cpp/tools/format_probe.py) reads it as these documents describe, without code from SCID or scidtopgn. It also works out each entry's derived fields, except the stored line, from its game, and checks references, lengths, and record boundaries. It doesn't check every bound above: it accepts a FEN with more than 16 pieces of a side, which SCID refuses.

[SCID_FORMAT_AUDIT.md](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/SCID_FORMAT_AUDIT.md#verification) gives the commands, the databases, and the results. The names in the **Evidence** columns, such as `dates`, are its databases. Tests that only write and read with scidtopgn aren't used as evidence.

**Not resolved:**

- Other versions and programs, as above.
- Counts too large for a file that could be tried, such as the most games. They were tried by calling SCID's code.
- What base types mean, beyond the number: SCID's interface defines them.
