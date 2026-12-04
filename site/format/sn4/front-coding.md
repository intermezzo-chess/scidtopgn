---
title: "Front coding and name ordering"
description: "How each name shares a prefix with the one before it, and the order SCID requires."
permalink: format/sn4/front-coding/index.html
eleventyNavigation:
    key: "Front coding and name ordering"
    parent: "Name file (.sn4)"
    order: 2
---
Each name is stored as the bytes it shares with the previous name of its section, and the rest. The prefix is of the previous name's **bytes as stored**, so it can end inside a character, and only the whole name's bytes can be decoded as text.

Illustrative pseudocode, which checks the bounds a damaged file can break:

```text
previous = empty
for i in 0 .. number of names - 1:
    id        = read_uint(3 if number of names >= 65536 else 2)
    frequency = read_uint(3 if maximum >= 65536 else 2 if maximum >= 256 else 1)
    length    = read_uint(1)
    prefix    = read_uint(1) if i > 0 else 0
    fail if id >= number of names, or an earlier name has it
    fail if prefix > length or prefix > length of previous
    name      = first `prefix` bytes of previous, then read_bytes(length - prefix)
    previous  = name
```

`read_uint` and `read_bytes` fail at the end of the file. SCID's reader doesn't check any of these bounds.

In `tests/data/accents.sn4`, the record at offset 0x84 has a prefix that ends inside a character, after the record at 0x73. `ü` is `c3 bc`, `Ä` is `c3 84`, and `É` is `c3 89`:

```text
offset  ID     freq len prefix suffix
0x73    00 04  01   0c  00     c3 84 "rger, Hans"    Ärger, Hans
0x84    00 08  01   06  01     89 "mile"             Émile: the prefix is c3
```

## Order

A section's names are in this order:

1. By first byte, as an unsigned number. An empty name's first byte is 0.
2. Among names with the same first byte, by comparing bytes as **signed** numbers, with a 0 after the last byte of each name.

So in a name after its first byte, a byte of `80` or more comes before the end of a shorter name, which comes before ASCII. But a name that starts with such a byte comes after every name that starts with ASCII. `tests/data/accents.sn4` lists its players in this order:

```text
Abc, Bé, Blübaum, Matthias, Bl, Blagojević, Dragisa, Bz, Zed, Ärger, Hans, Émile, Øst, Ole
```

Two names of a section can't be the same.

**Platform.** The second rule is C++ `char` comparison on a platform where `char` is signed, such as x86 and Apple arm64. Built with an unsigned `char`, the default for example on Linux on arm64, SCID compares the bytes as unsigned and refuses a file in the order above. A file is portable between the two only if its names don't depend on the difference. scidtopgn and the compatibility check use signed comparison everywhere.

**SCID's behavior.** SCID compares a name only with the one before it, and only if both have the same first byte. It refuses to open a file in which such a pair breaks the second rule or is the same name ("Error opening name file"). It opens a file that breaks only the first rule, but its name lookups then search the wrong part of the list, and can miss names. It takes as many names in a row as start with each byte, and warns "namebase is denormalized" only if the middle one of those starts with another: it opens `A1`, `A2`, `B1`, `A3`, `B2`, `B3` without a warning, and doesn't find `A3` or `B1`.

| Rule | SCID vs. PC 4.26 | Evidence | scidtopgn |
| --- | --- | --- | --- |
| Front coding | [`nameStr`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/namebase.cpp#l208), [`strPrefix`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/misc.cpp#l386) | Probe `namecases`, `tests/data/accents` | [`read_sn4`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/namebase.rs), [`compute_prefix`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/namebase.rs) |
| Order within a first byte | [`StrTree<C>::AddLast`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/strtree.h#l485), [`strCompare_INLINE`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/misc.h#l193) | Probes `order`, `signed`, `unsigned`, `duplicate`, with both kinds of `char` | [`scid_order`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/namebase.rs). Differs when reading: [any order is accepted](/compatibility/#files-scid-refuses-or-misreads) |
| Order of first bytes | [`StrTree<C>::MakeList`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/strtree.h#l273), [`StrTree<C>::MakeTree`](https://sourceforge.net/p/scidvspc/code/3570/tree/src/strtree.h#l340) | Probes `firstbyte`, `limits`; `tcscid` run on the names above | [`scid_order`](https://github.com/intermezzo-chess/scidtopgn/blob/main/crates/scidtopgn/src/namebase.rs) |
