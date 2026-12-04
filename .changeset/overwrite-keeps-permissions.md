---
default: patch
---

# Overwriting a database keeps its files' permissions

`import --overwrite` and `merge --overwrite` now give each new `.si4`,
`.sn4`, and `.sg4` file the permissions of the file it replaces, or of the
file a replaced link points to. Before, the new files got default
permissions, which could make a private database readable by others. A
read-only file is replaced by a read-only one. If a file's permissions can't
be read or set, the command fails and leaves the database as it was.
