//! The three conversions of the `heck` crate that `CubeCL`'s macros use.
//!
//! Temporary, until the macros are in Rattle too. The names and the algorithm are those of the `heck` seed. Only its
//! special case for the Greek letter sigma at the end of a word is left out.
//!
//! The macro crates include this file with `#[path]`. They run inside the compiler, so they can't depend on
//! `cubecl-maraca`, which needs the Rattle library.

/// `snake_case`
#[allow(clippy::wrong_self_convention)]
pub trait ToSnakeCase {
    /// Words in lowercase, with an underscore between two.
    fn to_snake_case(self) -> String;
}

impl ToSnakeCase for &str {
    fn to_snake_case(self) -> String {
        convert(
            self,
            Style {
                words_upper: false,
                rest_upper: false,
                separator: Some('_'),
            },
        )
    }
}

/// `SHOUTY_SNAKE_CASE`
#[allow(clippy::wrong_self_convention)]
pub trait ToShoutySnakeCase {
    /// Words in uppercase, with an underscore between two.
    fn to_shouty_snake_case(self) -> String;
}

impl ToShoutySnakeCase for &str {
    fn to_shouty_snake_case(self) -> String {
        convert(
            self,
            Style {
                words_upper: true,
                rest_upper: true,
                separator: Some('_'),
            },
        )
    }
}

/// `PascalCase`
#[allow(clippy::wrong_self_convention)]
pub trait ToPascalCase {
    /// Each word starts with a capital, with nothing between two.
    fn to_pascal_case(self) -> String;
}

impl ToPascalCase for &str {
    fn to_pascal_case(self) -> String {
        convert(
            self,
            Style {
                words_upper: true,
                rest_upper: false,
                separator: None,
            },
        )
    }
}

/// Which characters are written in uppercase, and what stands between two words.
struct Style {
    /// The first character of each word.
    words_upper: bool,
    /// All other characters.
    rest_upper: bool,
    separator: Option<char>,
}

/// A separator is neither a letter nor a digit. Digits have no case.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Separator,
    Uncased,
    Lower,
    Upper,
}

fn kind(c: char) -> Kind {
    if !c.is_alphanumeric() {
        Kind::Separator
    } else if c.is_lowercase() {
        Kind::Lower
    } else if c.is_uppercase() {
        Kind::Upper
    } else {
        Kind::Uncased
    }
}

/// It looks at each character once, with the next one, and writes it at once.
fn convert(text: &str, style: Style) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 4 + 4);
    let mut rest = text.chars().peekable();
    // `last` is the last letter with a case in this run of letters and digits.
    let (mut in_word, mut last) = (false, Kind::Uncased);

    while let Some(c) = rest.next() {
        let own = kind(c);
        if own == Kind::Separator {
            in_word = false;
            last = Kind::Uncased;
            continue;
        }

        let after = rest.peek().map_or(Kind::Separator, |next| kind(*next));
        let mut upper = style.rest_upper;
        if !in_word || starts_word(last, own, after) {
            upper = style.words_upper;
            if !out.is_empty() {
                out.extend(style.separator);
            }
            in_word = true;
        }

        if upper {
            out.extend(c.to_uppercase());
        } else {
            out.extend(c.to_lowercase());
        }
        if own != Kind::Uncased {
            last = own;
        }
    }
    out
}

/// Whether a word starts here, inside a run of letters and digits: `hello|World` and `XML|Http`.
fn starts_word(last: Kind, own: Kind, after: Kind) -> bool {
    own == Kind::Upper
        && (last == Kind::Lower || (last == Kind::Upper && after == Kind::Lower))
}
