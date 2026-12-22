#![cfg_attr(docsrs, feature(doc_cfg))]

mod builder;
mod dot;
mod error;
mod header;
mod parser;
mod rfc2047;

pub use builder::MailBuilder;
pub use dot::{DotStep, DotStuffer, DotUnstuffer};
pub use error::{Error, Result};
pub use parser::{
  AttachmentMeta, DEFAULT_MAX_HEADER_LINE_BYTE, DEFAULT_MAX_HEADER_TOTAL_BYTE,
  DEFAULT_MAX_NEST_DEPTH, DEFAULT_MAX_SNIPPET_BYTE, MimeParser, ParsedMail, ParserCfg,
};
pub use rfc2047::decode_rfc2047;
