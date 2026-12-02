---
default: patch
---

# Export tag names and values that PGN can't hold so they import again

`Game::to_pgn`, and so the CLI's export, writes each line feed in a name or other tag value as a space, and each whitespace character or `]` in a tag name, or an empty tag name, as `_`. A database can hold them, but PGN can't: written as they were, reading the export back skipped the game up to the next tag line, or lost the whole game. The stored names and tags aren't changed, and other characters, control characters included, are exported as before.
