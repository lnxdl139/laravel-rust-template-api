#![allow(
    clippy::unused_async,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::too_many_lines,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::similar_names,
    clippy::too_many_arguments,
    clippy::needless_pass_by_value,
    clippy::manual_let_else,
    clippy::struct_excessive_bools,
    clippy::uninlined_format_args,
    clippy::items_after_statements,
    clippy::default_trait_access,
    clippy::redundant_clone,
    clippy::map_unwrap_or,
    clippy::single_match_else,
    clippy::doc_markdown,
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    clippy::module_name_repetitions,
    clippy::decimal_bitwise_operands,
    clippy::unreadable_literal,
    clippy::cast_lossless,
    clippy::wildcard_imports,
    clippy::match_wildcard_for_single_variants,
    clippy::ignored_unit_patterns,
    clippy::let_underscore_untyped,
    clippy::semicolon_if_nothing_returned,
    clippy::implicit_clone,
    clippy::inefficient_to_string,
    clippy::trivially_copy_pass_by_ref,
    clippy::type_complexity
)]
mod support;

#[path = "account/email_confirm.rs"]
mod email_confirm;
#[path = "account/mfa.rs"]
mod mfa;
#[path = "account/passkey_deletion.rs"]
mod passkey_deletion;
#[path = "account/profile.rs"]
mod profile;
