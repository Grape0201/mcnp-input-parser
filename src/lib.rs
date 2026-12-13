pub mod analysis;
pub mod ast;
pub mod lexer;
pub mod lsp;
pub mod parse;
pub mod parser;
pub mod preprocess;
pub mod shortcut;
pub mod templates;
pub mod validate;

pub use crate::analysis::{
    analyze_diagnostics, analyze_symbols, detect_block_at_line, format_inspect_report,
    format_symbols_report, format_validation_report, inspect_target, inspect_target_entity,
    resolve_symbol_at_position, InspectReport, InspectTarget, McnpBlockKind, ResolvedCursorTarget,
    SymbolsReport, ValidationReport,
};
pub use crate::parse::{
    parse_mcnp_input, parse_mcnp_input_lossy, CardLineSpans, LossyParseResult, ParseError,
};
pub use crate::templates::{get_template, list_templates, TemplateTopic};
pub use crate::validate::{
    validate_mcnp_input, ErrorCode, Severity, ValidationCategory, ValidationError,
};
