---
default: patch
---

# Export braces in comments as parentheses

`Game::to_pgn`, and so the CLI's export, writes each `{` in a comment as `(` and each `}` as `)`, as SCID vs. PC's PGN window does. A `}` written as it was ended the comment, so reading the export back lost the rest of the comment, or read it as moves or a result: text of `a } 1-0 b` before a game came back as a game with no moves and the result 1-0. The stored comment isn't changed, and comments without braces are exported as before.
