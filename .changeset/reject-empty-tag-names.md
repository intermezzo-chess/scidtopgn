---
default: patch
---

# Reject a game with an empty tag name instead of storing a record that can't be read back

`Database::add_game` and `Database::update_game` return the new `Error::EmptyTagName` for a game with a tag whose name is empty, and leave the database unchanged. A record ends its tags at a name of length 0, so such a game was stored without an error, but reading it back failed as a corrupt game. Only the library can create an empty tag name, through `Game::add_tag` or `Game::tags`; PGN import can't.
