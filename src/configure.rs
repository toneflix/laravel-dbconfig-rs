use laravel::http::UploadedFile;
use serde_json::{Map, Value};

use crate::configuration::Configuration;
use crate::value::dot_get;

/// Read and write configuration options, the counterpart of PHP's `Configure` helper.
pub struct Configure;

impl Configure {
    /// The value of `key`, which may reach into a JSON value with dots (`mail.from`).
    pub async fn get(key: &str) -> laravel::Result<Option<Value>> {
        let config = Configuration::build(false).await?;

        Ok(dot_get(&config, key)
            .filter(|value| !value.is_null())
            .cloned())
    }

    /// The value of `key`, or `default` when it is missing or null.
    pub async fn get_or(key: &str, default: impl Into<Value>) -> laravel::Result<Value> {
        Ok(Self::get(key).await?.unwrap_or_else(|| default.into()))
    }

    /// Every option except secrets, as a key and value map.
    pub async fn all() -> laravel::Result<Map<String, Value>> {
        Configuration::build(false).await
    }

    /// Every option including secrets, read without the cache.
    pub async fn all_with_secrets() -> laravel::Result<Map<String, Value>> {
        Configuration::build(true).await
    }

    /// Set the values of several options and return the rebuilt configuration.
    pub async fn set<K, V>(
        values: impl IntoIterator<Item = (K, V)>,
    ) -> laravel::Result<Map<String, Value>>
    where
        K: AsRef<str>,
        V: Into<Value>,
    {
        Configuration::set_config(values, false).await
    }

    /// Store an uploaded file as the value of a `file` option.
    pub async fn set_file(key: &str, upload: &UploadedFile) -> laravel::Result<Map<String, Value>> {
        Configuration::set_files(key, &[upload]).await
    }

    /// Store uploaded files as the value of a `files` option, replacing its files in order.
    pub async fn set_files(
        key: &str,
        uploads: &[&UploadedFile],
    ) -> laravel::Result<Map<String, Value>> {
        Configuration::set_files(key, uploads).await
    }
}

/// The value of `key`. See [`Configure::get`].
pub async fn get(key: &str) -> laravel::Result<Option<Value>> {
    Configure::get(key).await
}

/// The value of `key`, or `default`. See [`Configure::get_or`].
pub async fn get_or(key: &str, default: impl Into<Value>) -> laravel::Result<Value> {
    Configure::get_or(key, default).await
}

/// Every option except secrets. See [`Configure::all`].
pub async fn all() -> laravel::Result<Map<String, Value>> {
    Configure::all().await
}

/// Every option including secrets. See [`Configure::all_with_secrets`].
pub async fn all_with_secrets() -> laravel::Result<Map<String, Value>> {
    Configure::all_with_secrets().await
}

/// Set several options. See [`Configure::set`].
pub async fn set<K, V>(
    values: impl IntoIterator<Item = (K, V)>,
) -> laravel::Result<Map<String, Value>>
where
    K: AsRef<str>,
    V: Into<Value>,
{
    Configure::set(values).await
}
