//! Zinc's blocks: its `{ }` ([`parser_rs::blocks::brackets`], by its
//! tokens, the `{ }` ones), the one model of the editor's folds, declarations' ends and
//! what a line break closes.

use parser_rs::blocks::{Block, Close};
use parser_rs::tokenize_lossy;

/// The blocks of `src`, in the order they open.
pub fn blocks(src: &str) -> Vec<Block> {
    let mut all = parser_rs::blocks::brackets(&tokenize_lossy(src, &crate::lexer::SPEC).tokens);
    all.retain(|b| b.opener == "{");
    all
}

/// What a line broken after line `line` of `src` closes: a `{` there
/// left open gets its `}` ([`parser_rs::blocks::to_close`]).
pub fn close_after(src: &str, line: usize) -> Option<Close> {
    let closer = parser_rs::blocks::to_close(&blocks(src), line)?.closer;
    Some(Close { closer: Some(closer), insert: None })
}

#[cfg(test)]
#[path = "blocks.test.rs"]
mod tests;
