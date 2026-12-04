//! What makes SCID vs. PC refuse a database, or one of its games, that
//! scidtopgn reads: [`NameOrderProblem`] and [`GameProblem`].

use std::fmt;

use crate::gfile::GF_BLOCKSIZE;
use crate::namebase::NameType;

/// Two neighbouring names of a kind that the name file stores in an order
/// that makes SCID vs. PC refuse the database, or fail to find names in it.
/// scidtopgn reads them, and puts the names in order when it writes the
/// name file.
///
/// Names are in order by first byte as an unsigned number, then by bytes as
/// signed numbers, with a 0 after the last byte of each name. SCID refuses
/// a database only for two neighbouring names with the same first byte
/// that break this order or are the same. Names with different first bytes
/// out of order are a [`NameOrderKind::FirstByte`] problem. The comparison
/// is of the bytes the file stores, so a name stored once as Latin-1 and
/// once as UTF-8 isn't stored twice. SCID reads a name only up to its first
/// NUL byte, so names that differ only after one are the same to it.
///
/// [`Database::name_order_problems`](crate::Database::name_order_problems)
/// lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct NameOrderProblem {
    /// The kind of the two names.
    pub name_type: NameType,
    /// What is wrong with their order.
    pub kind: NameOrderKind,
    /// The name stored first, as it is read.
    pub previous: String,
    /// The name stored after it, as it is read.
    pub name: String,
}

/// What is wrong with the order of two neighbouring names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NameOrderKind {
    /// Both names start with the same byte, and the second sorts before the
    /// first. SCID refuses to open the database.
    OutOfOrder,
    /// The two names are the same to SCID: they have the same bytes before
    /// their first NUL byte, if any. SCID refuses to open the database.
    Repeated,
    /// The second name starts with a lower byte than the first. SCID opens
    /// the database, but can fail to find names in it.
    FirstByte,
}

impl NameOrderKind {
    /// Returns whether SCID refuses to open a database whose names have
    /// this problem.
    pub fn scid_refuses(self) -> bool {
        match self {
            NameOrderKind::OutOfOrder | NameOrderKind::Repeated => true,
            NameOrderKind::FirstByte => false,
        }
    }
}

/// Describes the problem, such as `player names "Ab" and "Aa" are out of
/// order`.
impl fmt::Display for NameOrderProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let NameOrderProblem {
            name_type,
            kind,
            previous,
            name,
        } = self;
        match kind {
            NameOrderKind::OutOfOrder => {
                write!(f, "{name_type} names \"{previous}\" and \"{name}\" are out of order")
            }
            NameOrderKind::Repeated if previous == name => {
                write!(f, "{name_type} name \"{name}\" is stored twice")
            }
            NameOrderKind::Repeated => write!(
                f,
                "{name_type} names \"{previous}\" and \"{name}\" are the same before a NUL byte"
            ),
            NameOrderKind::FirstByte => write!(
                f,
                "{name_type} name \"{name}\" comes after \"{previous}\", which starts with a higher byte"
            ),
        }
    }
}

/// A field of an index entry that refers to a name by ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameField {
    /// The White player.
    White,
    /// The Black player.
    Black,
    /// The event.
    Event,
    /// The site.
    Site,
    /// The round.
    Round,
}

impl NameField {
    /// Returns the kind of name the field refers to.
    pub fn name_type(self) -> NameType {
        match self {
            NameField::White | NameField::Black => NameType::Player,
            NameField::Event => NameType::Event,
            NameField::Site => NameType::Site,
            NameField::Round => NameType::Round,
        }
    }
}

/// Names the field, such as `White player` or `event`.
impl fmt::Display for NameField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            NameField::White => "White player",
            NameField::Black => "Black player",
            NameField::Event => "event",
            NameField::Site => "site",
            NameField::Round => "round",
        })
    }
}

/// Something in a game's index entry that makes SCID vs. PC refuse the
/// game or the database, though scidtopgn reads the game.
///
/// [`Database::game_problems`](crate::Database::game_problems) lists a
/// game's problems.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GameProblem {
    /// No name in the name file has the ID the entry gives. SCID refuses to
    /// open the database. scidtopgn reads the name as `?`.
    MissingName {
        /// The field that gives the ID.
        field: NameField,
        /// The ID.
        id: u32,
    },
    /// The game's record crosses a block of the game file. SCID reports the
    /// game as corrupt.
    CrossesBlock {
        /// The record's offset in the game file.
        offset: u32,
        /// The record's length in bytes.
        length: u32,
    },
}

impl GameProblem {
    /// Returns the problem of a record at `offset`, `length` bytes long, if
    /// it crosses a block. A record of 0 bytes crosses none.
    pub(crate) fn crossing(offset: u32, length: u32) -> Option<GameProblem> {
        let block = |byte: u64| byte / GF_BLOCKSIZE as u64;
        let first = u64::from(offset);
        let last = (first + u64::from(length)).checked_sub(1)?;
        (length > 0 && block(first) != block(last))
            .then_some(GameProblem::CrossesBlock { offset, length })
    }
}

/// Describes the problem, such as `White player ID 9 has no name`.
impl fmt::Display for GameProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GameProblem::MissingName { field, id } => write!(f, "{field} ID {id} has no name"),
            GameProblem::CrossesBlock { offset, length } => write!(
                f,
                "Game data at byte {offset}, {length} bytes long, crosses a block of {GF_BLOCKSIZE} bytes"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLOCK: u32 = GF_BLOCKSIZE as u32;

    #[test]
    fn test_crossing() {
        // A record that ends at the end of a block, or starts at the next,
        // stays inside one.
        assert_eq!(GameProblem::crossing(0, BLOCK - 1), None);
        assert_eq!(GameProblem::crossing(1, BLOCK - 1), None);
        assert_eq!(GameProblem::crossing(BLOCK, 10), None);
        assert_eq!(GameProblem::crossing(BLOCK - 10, 0), None);
        assert_eq!(
            GameProblem::crossing(BLOCK - 10, 11),
            Some(GameProblem::CrossesBlock {
                offset: BLOCK - 10,
                length: 11
            })
        );
        assert_eq!(
            GameProblem::crossing(2, BLOCK - 1),
            Some(GameProblem::CrossesBlock {
                offset: 2,
                length: BLOCK - 1
            })
        );
        // Offsets near the 32-bit limit don't overflow.
        assert!(GameProblem::crossing(u32::MAX, 2).is_some());
        assert_eq!(GameProblem::crossing(u32::MAX, 1), None);
    }

    #[test]
    fn test_display() {
        let problem = |kind| NameOrderProblem {
            name_type: NameType::Player,
            kind,
            previous: "B".into(),
            name: "A".into(),
        };
        assert_eq!(
            problem(NameOrderKind::OutOfOrder).to_string(),
            r#"player names "B" and "A" are out of order"#
        );
        assert_eq!(
            NameOrderProblem {
                previous: "A".into(),
                ..problem(NameOrderKind::Repeated)
            }
            .to_string(),
            r#"player name "A" is stored twice"#
        );
        assert_eq!(
            NameOrderProblem {
                previous: "A\0a".into(),
                name: "A\0b".into(),
                ..problem(NameOrderKind::Repeated)
            }
            .to_string(),
            "player names \"A\0a\" and \"A\0b\" are the same before a NUL byte"
        );
        assert_eq!(
            problem(NameOrderKind::FirstByte).to_string(),
            r#"player name "A" comes after "B", which starts with a higher byte"#
        );
        assert_eq!(
            GameProblem::MissingName {
                field: NameField::Black,
                id: 9
            }
            .to_string(),
            "Black player ID 9 has no name"
        );
        assert_eq!(
            GameProblem::CrossesBlock {
                offset: 131_062,
                length: 120
            }
            .to_string(),
            "Game data at byte 131062, 120 bytes long, crosses a block of 131072 bytes"
        );
    }
}
