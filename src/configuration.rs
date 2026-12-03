use laravel::cache;
use laravel::db::{self, col, values};
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::stream::TryStreamExt;
use serde_json::{Map, Value};

use crate::value::{self, SECRET_MASK};
use crate::{DbConfigConfig, Error};

/// The cache key that holds the built configuration.
pub const CACHE_KEY: &str = "laravel-dbconfig.configurations::build";

/// How many rows are read per query when building the configuration.
const CHUNK_SIZE: u64 = 500;

/// A row of the configurations table.
#[derive(Debug, Clone, db::FromRow)]
pub struct Configuration {
    pub id: i64,
    pub key: String,
    pub title: Option<String>,
    #[db(rename = "type")]
    pub kind: String,
    pub group: String,
    pub value: Option<String>,
    pub count: Option<i32>,
    pub max: Option<i32>,
    pub col: Option<i32>,
    pub hint: Option<String>,
    pub autogrow: bool,
    pub secret: bool,
    #[db(json)]
    pub choices: Option<Value>,
}

impl Configuration {
    /// The configured name of the configurations table.
    pub fn table() -> String {
        laravel::config()
            .section::<DbConfigConfig>()
            .tables
            .configurations
            .clone()
    }

    /// Find the option stored under `key`.
    pub async fn find(key: &str) -> laravel::Result<Option<Self>> {
        db::table(Self::table())
            .filter(col("key").eq(key))
            .first()
            .await
    }

    /// Whether an option is stored under `key`.
    pub async fn exists(key: &str) -> laravel::Result<bool> {
        db::table(Self::table())
            .filter(col("key").eq(key))
            .exists()
            .await
    }

    /// The option's value, cast by its type.
    pub async fn cast_value(&self) -> laravel::Result<Value> {
        if matches!(self.kind.as_str(), "file" | "files") {
            return crate::files::resolve(self).await;
        }

        Ok(value::from_stored(self.value.as_deref(), &self.kind))
    }

    /// Whether the option takes several values, the counterpart of PHP's `multiple` attribute.
    pub fn multiple(&self) -> bool {
        let has_choices = match &self.choices {
            Some(Value::Array(items)) => !items.is_empty(),
            Some(Value::Object(items)) => !items.is_empty(),
            _ => false,
        };

        (has_choices && self.autogrow) || (self.kind == "array" && self.count.unwrap_or(0) > 0)
    }

    /// Set the values of several options at once and return the rebuilt configuration.
    ///
    /// A secret keeps its stored value when it is set to the secret mask.
    ///
    /// # Errors
    ///
    /// Returns [`Error::NotFound`] when an option doesn't exist.
    pub async fn set_config<K, V>(
        values: impl IntoIterator<Item = (K, V)>,
        load_secret: bool,
    ) -> laravel::Result<Map<String, Value>>
    where
        K: AsRef<str>,
        V: Into<Value>,
    {
        for (key, value) in values {
            let value = value.into();

            if value.as_str() == Some(SECRET_MASK) {
                continue;
            }

            Self::persist_config(key.as_ref(), &value).await?;
        }

        forget_cache().await?;

        Self::build(load_secret).await
    }

    /// Store a single value, cast for the option's type.
    async fn persist_config(key: &str, value: &Value) -> laravel::Result<()> {
        let config = Self::find(key)
            .await?
            .ok_or_else(|| Error::NotFound(key.to_owned()))?;
        let stored = value::to_stored(value, &config.kind);

        db::table(Self::table())
            .filter(col("id").eq(config.id))
            .update(values! { value: stored, updated_at: laravel::now() })
            .await?;

        Ok(())
    }

    /// Store uploaded files as an option's value, replacing its earlier files in order, and
    /// return the rebuilt configuration. The counterpart of PHP's `doUpload`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::NotFound`] when the option doesn't exist, or [`Error::Upload`] when a
    /// file can't be stored.
    pub async fn set_files(
        key: &str,
        uploads: &[&UploadedFile],
    ) -> laravel::Result<Map<String, Value>> {
        let config = Self::find(key)
            .await?
            .ok_or_else(|| Error::NotFound(key.to_owned()))?;
        let stored = crate::files::upload(&config, uploads).await?;

        db::table(Self::table())
            .filter(col("id").eq(config.id))
            .update(values! { value: stored, updated_at: laravel::now() })
            .await?;

        forget_cache().await?;

        Self::build(false).await
    }

    /// The configuration as a key and value map, cached until an option changes.
    ///
    /// Secrets are left out unless `load_secret` is true, which also skips the cache.
    pub async fn build(load_secret: bool) -> laravel::Result<Map<String, Value>> {
        if load_secret || laravel::config().section::<DbConfigConfig>().disable_cache {
            return Self::build_config(load_secret).await;
        }

        cache::remember(CACHE_KEY, 3650.days(), async || {
            Self::build_config(false).await
        })
        .await
    }

    /// Read the configuration from the database, a page of rows at a time.
    pub async fn build_config(load_secret: bool) -> laravel::Result<Map<String, Value>> {
        let mut query = db::table(Self::table());

        if !load_secret {
            query = query.filter(col("secret").eq(false));
        }

        let mut pages = query.chunk_by_id::<Self>(CHUNK_SIZE, "id");
        let mut config = Map::new();

        while let Some(rows) = pages.try_next().await? {
            for row in rows {
                let value = row.cast_value().await?;

                config.insert(row.key, value);
            }
        }

        Ok(config)
    }
}

/// Clear the cached configuration.
pub async fn forget_cache() -> laravel::Result<()> {
    cache::forget(CACHE_KEY).await?;

    Ok(())
}
