---
default: patch
---

# Keep the next game after a failed header

A line starting with `[` that isn't a tag no longer takes the next game with it, when no tag of the header has been read yet: the failed header ends at that line — the tag parser reads no tag out of it — and the first well-formed tag after it starts a new game. Once a tag has been read, a malformed line is part of the failed header however the tag parser reads it, so its remaining tag lines are skipped with the game. A broken tag still ends its header with the failed game — its remaining tag lines are skipped — whether it is missing its opening quote, its value, or its closing quote. A malformed first tag with one of the PGN standard's tag names is a broken tag too, even with a multiword value missing its quotes or its opening quote glued to the name. A broken tag after the header ended starts a broken header instead: its remaining tags and moves are skipped with the failed game. A game without a result now also ends at a tag line indented with whitespace other than spaces and tabs, as text before a game already does, instead of failing at the `[` and skipping to the end of the input.
