use laravel::console::{Console, clap};
use serde_json::Value;

use crate::ConfigOption;
use crate::configuration::Configuration;
use crate::value::{VALID_TYPES, as_float, as_int, is_truthy};

/// Creates a new configuration option.
#[derive(clap::Parser)]
#[command(name = "dbconfig:create")]
pub struct ConfigCreate {
    /// The key of the config option to create.
    key: Option<String>,
    /// The title of the config option to create.
    title: Option<String>,
    /// The default value for the config option.
    value: Option<String>,
    /// The expected type of the config option.
    #[arg(value_name = "TYPE")]
    kind: Option<String>,
    /// Add a hint for the config option.
    hint: Option<String>,
    /// If the config option expects predefined values, provide those options here.
    choices: Vec<String>,
    /// Set the default group for the config option.
    #[arg(short, long, default_value = "main")]
    group: String,
    /// Determines if the config option is a secret.
    #[arg(short, long)]
    secret: bool,
    /// No confirmation will be required.
    #[arg(short, long)]
    force: bool,
    /// The number of columns this config option is to take (when looping in the UI).
    #[arg(short, long, default_value_t = 6)]
    cols: i32,
    /// If the config option is of type int, float, number or integer, set a max value.
    #[arg(short, long)]
    max: Option<i32>,
}

#[laravel::console::command]
impl ConfigCreate {
    async fn handle(self, console: &mut Console) -> laravel::Result<u8> {
        let kind = Self::config_type(console, self.kind.as_deref()).await?;
        let key = Self::config_key(console, self.key.as_deref()).await?;

        let title = match self.title.filter(|title| !title.is_empty()) {
            Some(title) => title,
            None => {
                console
                    .ask("What should be the title for this config?")
                    .await?
            }
        };

        let value = if matches!(kind.as_str(), "file" | "files" | "json") {
            if kind == "json" {
                Value::String("{}".into())
            } else {
                Value::Null
            }
        } else {
            let value = match self.value.filter(|value| !value.is_empty()) {
                Some(value) => value,
                None => {
                    console
                        .ask("What should be the default value for this config?")
                        .await?
                }
            };

            Self::cast_default(&kind, value)
        };

        let hint = match self.hint.filter(|hint| !hint.is_empty()) {
            Some(hint) => hint,
            None if !self.force => console.ask("Add an optional hint?").await?,
            None => String::new(),
        };

        if key.is_empty() || title.is_empty() {
            console.error("We could not save your config, please provide a valid key and title.");

            return Ok(1);
        }

        let question =
            format!("Are you sure you want to continue creating the {key} config option?");

        if !self.force && !console.confirm(question).await? {
            return Ok(0);
        }

        ConfigOption::new(&key, title)
            .kind(kind)
            .value(value)
            .hint(hint)
            .group(self.group)
            .secret(self.secret)
            .col(self.cols)
            .max(self.max)
            .choices(self.choices)
            .save()
            .await?;

        console.info(format!(
            "Your configuration option \"{key}\" has been created successfully."
        ));

        Ok(0)
    }

    /// The given type, or the type picked from the list when none or an unsupported one is given.
    async fn config_type(console: &mut Console, given: Option<&str>) -> laravel::Result<String> {
        let question = match given.filter(|kind| !kind.is_empty()) {
            Some(kind) if VALID_TYPES.contains(&kind) => return Ok(kind.to_owned()),
            Some(kind) => {
                format!("The type you provided `{kind}` is not supported, choose from the list.")
            }
            None => "What type of value should this config expect?".to_owned(),
        };

        Ok(console
            .choice(question, VALID_TYPES.map(String::from))
            .await?)
    }

    /// The given key, asking again while the key is missing or already taken.
    async fn config_key(console: &mut Console, given: Option<&str>) -> laravel::Result<String> {
        let mut key = match given.filter(|key| !key.is_empty()) {
            Some(key) => key.to_owned(),
            None => console
                .ask("What should be the key for this config (snake_cased or whatever you like)?")
                .await?,
        };

        while Configuration::exists(&key).await? {
            key = console
                .ask("This configuration key already exists and cannot be used, please enter another key.")
                .await?;
        }

        Ok(key)
    }

    fn cast_default(kind: &str, value: String) -> Value {
        let value = Value::String(value);

        match kind {
            "bool" => Value::Bool(is_truthy(&value)),
            "number" | "integer" => Value::from(as_int(&value)),
            "float" => Value::from(as_float(&value)),
            _ => value,
        }
    }
}
