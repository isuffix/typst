//! Parser and syntax tree for Typst.

pub mod ast;
pub mod package;

mod highlight;
mod kind;
mod lexer;
mod lines;
mod node;
mod parser;
mod path;
mod reparser;
mod set;
mod source;
mod span;

pub use self::highlight::{Tag, highlight, highlight_html};
pub use self::kind::SyntaxKind;
pub use self::lexer::{
    is_id_continue, is_id_start, is_ident, is_newline, is_valid_label_literal_id,
    link_prefix, split_newlines,
};
pub use self::lines::Lines;
pub use self::node::{
    Diagnosis, LinkedChildren, LinkedNode, Side, SyntaxDiagnostic, SyntaxNode,
};
pub use self::package::PreferredCompilerVersion;
pub use self::parser::{parse, parse_code, parse_math};
pub use self::path::{
    FileId, PathError, RealizeError, RootedPath, VirtualPath, VirtualRoot,
    VirtualizeError,
};
pub use self::source::Source;
pub use self::span::{
    DiagSpan, DiagSpanKind, LooselySpanned, RangeMapper, Span, SpanKind, SpanNumber,
    Spanned, SubRange,
};

use self::lexer::Lexer;
use self::parser::{reparse_block, reparse_markup};

/// A syntax mode of Typst which can be evaluated.
///
/// The root of a syntax tree can only be one of these three modes.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum SyntaxMode {
    /// Text and markup, as in the top level.
    Markup,
    /// Math atoms, operators, etc., as in equations.
    Math,
    /// Keywords, literals and operators, as after hashes.
    Code,
}

/// A mode of parsing/lexing a portion of Typst code. Also useful for lexical
/// analysis or IDE features.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum ParseMode {
    /// Text and markup, as in the top level.
    Markup,
    /// Math atoms, operators, etc., as in equations.
    Math,
    /// Keywords, literals and operators, as after hashes.
    Code,
    /// String content and escapes, as in string literals.
    String,
    /// Raw text or a language tag, either inline or a block.
    ///
    /// Uniquely, raw text never recurses into another [`ParseMode`].
    Raw,
}

impl From<SyntaxMode> for ParseMode {
    fn from(value: SyntaxMode) -> Self {
        match value {
            SyntaxMode::Markup => Self::Markup,
            SyntaxMode::Math => Self::Math,
            SyntaxMode::Code => Self::Code,
        }
    }
}

impl TryFrom<ParseMode> for SyntaxMode {
    type Error = ();

    fn try_from(value: ParseMode) -> Result<Self, Self::Error> {
        match value {
            ParseMode::Markup => Ok(Self::Markup),
            ParseMode::Math => Ok(Self::Math),
            ParseMode::Code => Ok(Self::Code),
            ParseMode::String => Err(()),
            ParseMode::Raw => Err(()),
        }
    }
}
