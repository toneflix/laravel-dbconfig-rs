use laravel::db::{self, col, values};
use serde_json::Value;

use crate::Error;
use crate::configuration::{Configuration, forget_cache};
use crate::value;

/// A configuration option to create or replace, the counterpart of the attributes passed to
/// PHP's `Configuration::updateOrCreate` by `dbconfig:create` and the seeder.
#[derive(Debug, Clone)]
pub struct ConfigOption {
    pub key: String,
    pub title: String,
    pub value: Value,
    pub kind: String,
    pub hint: String,
    pub group: String,
    pub secret: bool,
    pub col: Option<i32>,
    pub max: Option<i32>,
    pub count: Option<i32>,
    pub autogrow: bool,
    pub choices: Vec<Value>,
}

impl ConfigOption {
    /// Start an option of type `string` in the `main` group.
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            value: Value::Null,
            kind: "string".into(),
            hint: String::new(),
            group: "main".into(),
            secret: false,
            col: Some(12),
            max: None,
            count: None,
            autogrow: false,
            choices: Vec::new(),
        }
    }

    pub fn value(mut self, value: impl Into<Value>) -> Self {
        self.value = value.into();
        self
    }

    pub fn kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = kind.into();
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = group.into();
        self
    }

    pub fn secret(mut self, secret: bool) -> Self {
        self.secret = secret;
        self
    }

    pub fn col(mut self, col: i32) -> Self {
        self.col = Some(col);
        self
    }

    pub fn max(mut self, max: Option<i32>) -> Self {
        self.max = max;
        self
    }

    pub fn count(mut self, count: Option<i32>) -> Self {
        self.count = count;
        self
    }

    pub fn autogrow(mut self, autogrow: bool) -> Self {
        self.autogrow = autogrow;
        self
    }

    pub fn choices(mut self, choices: impl IntoIterator<Item = impl Into<Value>>) -> Self {
        self.choices = choices.into_iter().map(Into::into).collect();
        self
    }

    /// Insert the option, or replace the option that has the same key.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Invalid`] when the key or title is empty.
    pub async fn save(&self) -> laravel::Result<()> {
        if self.key.is_empty() || self.title.is_empty() {
            return Err(Error::Invalid.into());
        }

        let table = Configuration::table();
        let stored = value::to_stored(&self.value, &self.kind);
        let choices = Value::Array(self.choices.clone());
        let now = laravel::now();

        let attributes = values! {
            title: &self.title,
            "type": &self.kind,
            group: &self.group,
            value: stored,
            count: self.count,
            max: self.max,
            col: self.col,
            hint: &self.hint,
            autogrow: self.autogrow,
            secret: self.secret,
            choices: choices,
            updated_at: now.clone(),
        };

        if Configuration::exists(&self.key).await? {
            db::table(table.as_str())
                .filter(col("key").eq(&self.key))
                .update(attributes)
                .await?;
        } else {
            db::table(table.as_str())
                .insert(attributes.set("key", &self.key).set("created_at", now))
                .await?;
        }

        forget_cache().await
    }

    /// Insert or replace several options, the counterpart of PHP's seeder `upsert`.
    pub async fn sync(options: impl IntoIterator<Item = ConfigOption>) -> laravel::Result<()> {
        for option in options {
            option.save().await?;
        }

        Ok(())
    }
}
