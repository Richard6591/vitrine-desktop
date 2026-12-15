//! How the search box weighs what a person uses: among equally good matches the row opened more
//! often comes first, so the fourth time 「记事本」 is typed it is at the top rather than tied.
//!
//! The weight never overrules the kind of match: a fuzzy hit does not pass an exact name because
//! it was used a hundred times. Within one kind usage decides, then how early in the name the
//! query was found and how short the name is.

/// How often a result is counted before it stops gaining: an old favourite does not pin the top
/// of every list for ever, and a new one can pass it.
pub const SATURATION: u32 = 63;

/// The ordering number of a result: higher sorts first.
///
/// `score` is a [`crate::matcher::Match::score`] — the kind of match in its top byte, how early
/// in the name and how short the name below it; `uses` how often the result was opened.
pub fn order(score: u32, uses: u32) -> u64 {
    // Kind (top byte) | uses (6 bits) | the rest of the score (24 bits).
    ((score >> 24) as u64) << 40
        | (uses.min(SATURATION) as u64) << 24
        | (score & 0x00FF_FFFF) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The kind of match, as the top byte of a score: 1 fuzzy (worst) … 6 exact (best).
    const FUZZY: u32 = 1 << 24;
    const SUBSTRING: u32 = 2 << 24;
    const WORD_START: u32 = 4 << 24;
    const PREFIX: u32 = 5 << 24;

    /// A better kind of match wins however often the worse one was used.
    #[test]
    fn kind_outranks_usage() {
        assert!(order(PREFIX, 0) > order(FUZZY, SATURATION));
        assert!(order(SUBSTRING, 0) > order(FUZZY, SATURATION));
    }

    /// Within one kind the result opened more often comes first, even when it matched later in
    /// its name.
    #[test]
    fn usage_outranks_position() {
        let early = PREFIX | (255 << 16);
        let late = PREFIX | (250 << 16);
        assert!(order(early, 0) > order(late, 0));
        assert!(order(late, 1) > order(early, 0));
    }

    /// Usage stops counting at the saturation point, and a tie keeps the rest of the score.
    #[test]
    fn usage_saturates() {
        let a = order(WORD_START | 255 << 16, SATURATION);
        let b = order(WORD_START | 255 << 16, SATURATION + 1000);
        assert_eq!(a, b);
        assert!(a > order(WORD_START | 254 << 16, SATURATION));
    }
}
