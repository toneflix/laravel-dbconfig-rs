use laravel::errors::Status;

/// The errors returned by this package.
#[derive(Debug, thiserror::Error, Status)]
pub enum Error {
    /// No configuration option is stored under the key.
    #[error("{0} is not a valid configuration option")]
    #[status(404)]
    NotFound(String),
    /// The key or title of a new option is empty.
    #[error("We could not save your config, please provide a valid key and title.")]
    #[status(422)]
    Invalid,
    /// The value is not valid for the option's type.
    #[error("{value} is not a valid {kind} value for {key}")]
    #[status(422)]
    InvalidValue {
        key: String,
        value: String,
        kind: String,
    },
    /// A file could not be stored for the option.
    #[error("{0}")]
    #[status(422)]
    Upload(String),
}
