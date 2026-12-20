pub use database::message::Message;
pub use database::path::{existing_file_key_symbol, file_key_symbol, normalize_file_path};
pub use database::source::{
    DiagnosticCode, ExtractionReport, MessageDefinitionSource, MessageSourceError,
    MessageSourceResult, MessageTranslationSource, RawMessage, RawMessageDefinition,
    RawMessageTranslation, SourceDiagnostic, SourceOffsetList, SourceParseError,
};
pub use database::symbol::{get_key_symbol, key_symbol, KeySymbol, KeySymbolMap, KeySymbolSet};
pub use database::{DatabaseInsertStrategy, MessagesDatabase};
pub use error::{DatabaseError, DatabaseResult};
pub use message::meta::{MessageMeta, SourceFileMeta};
pub use message::source_file::{
    DefinitionFile, FilePosition, SourceFile, SourceFileKind, TranslationFile,
};
pub use message::value::MessageValue;
pub use message::variables::{
    collect_message_variables, MessageVariableInstance, MessageVariableType, MessageVariables,
    VariableName, VariableNameMap, VariableNameSet,
};

mod database;
mod error;
mod message;

// TODO: Allow this to be configurable, or determined by source files themselves through `meta`.
pub static DEFAULT_LOCALE: &str = "en-US";
