use laravel::console::{Console, clap};
use serde_json::Value;

use crate::Configure;
use crate::configuration::Configuration;

/// Set the value of a configuration.
#[derive(clap::Parser)]
#[command(name = "dbconfig:set")]
pub struct ConfigSet {
    /// The key of the config option to set (you can leave empty to pick from a list).
    option: Option<String>,
    /// The new value for the config option.
    value: Option<String>,
}

#[laravel::console::command]
impl ConfigSet {
    async fn handle(self, console: &mut Console) -> laravel::Result<u8> {
        let option = match self.option {
            Some(option) => option,
            None => {
                let keys: Vec<String> = Configure::all().await?.keys().cloned().collect();

                console
                    .choice("What do you want to configure?", keys)
                    .await?
            }
        };

        let value = match self.value {
            Some(value) => value,
            None => {
                console
                    .ask(format!(
                        "What do you want to set as the value for {option}?"
                    ))
                    .await?
            }
        };

        let Some(config) = Configuration::find(&option).await? else {
            console.error(format!("{option} is not a valid configuration option"));

            return Ok(1);
        };

        let Some(parsed) = Self::parse(&config.kind, &value) else {
            let kind = if matches!(config.kind.as_str(), "json" | "array") {
                "json"
            } else {
                &config.kind
            };

            console.error(format!("{value} is not a valid {kind} value for {option}"));

            return Ok(1);
        };

        Configure::set([(option.as_str(), parsed)]).await?;

        let shown = match Configure::get(&option).await? {
            Some(Value::String(text)) => text,
            Some(value) => value.to_string(),
            None => String::new(),
        };

        console.info(format!(
            "New configuration value for `{option}` is {shown}."
        ));

        Ok(0)
    }

    /// The value parsed for the option's type, or `None` when it isn't valid for that type.
    fn parse(kind: &str, value: &str) -> Option<Value> {
        match kind {
            "json" | "array" => {
                let normalized = value
                    .replace("\"[", "[")
                    .replace("]\"", "]")
                    .replace("\"{", "{")
                    .replace("}\"", "}")
                    .replace('\'', "\"");

                serde_json::from_str(value)
                    .ok()
                    .and_then(|_: Value| serde_json::from_str(&normalized).ok())
            }
            "string" | "text" | "textarea" => Some(Value::String(value.to_owned())),
            "bool" | "boolean" => match value {
                "1" | "true" => Some(Value::Bool(true)),
                "0" | "false" => Some(Value::Bool(false)),
                _ => None,
            },
            "number" | "integer" | "int" => value.trim().parse::<i64>().ok().map(Value::from),
            "float" => value.trim().parse::<f64>().ok().map(Value::from),
            _ => None,
        }
    }
}
