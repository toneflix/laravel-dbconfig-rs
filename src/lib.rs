//! A Laravel Rust package that configures your application with database entries, with support
//! for arrays and files.
//!
//! This is the Rust port of [`toneflix/laravel-dbconfig`](https://github.com/toneflix/laravel-dbconfig).
//! Register [`DbConfigServiceProvider`], run your migrations, then read and write options:
//!
//! ```ignore
//! dbconfig::set([("app_name", "Toneflix")]).await?;
//!
//! let name = dbconfig::get("app_name").await?;
//! ```

pub mod commands;
mod config;
mod configuration;
mod configure;
mod error;
pub mod files;
mod option;
mod provider;
pub mod value;

pub use config::{DbConfigConfig, Tables, UploadCollection};
pub use configuration::{CACHE_KEY, Configuration};
pub use configure::{Configure, all, all_with_secrets, get, get_or, set};
pub use error::Error;
pub use option::ConfigOption;
pub use provider::DbConfigServiceProvider;
