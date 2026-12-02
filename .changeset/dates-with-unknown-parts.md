---
default: patch
---

# Write each part of a date on its own when exporting

A date with some parts unknown is now exported as SCID writes it: digits
for each known part and `?`s for each unknown one. Before, an unknown month
or day was written as `00` when the year was unknown, and a known day was
dropped when the month was unknown, so `2020.??.06` came back as
`2020.??.??` on import. Complete dates are unchanged.
