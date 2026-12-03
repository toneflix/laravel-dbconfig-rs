use laravel::console::{Console, clap};
use serde_json::Value;

use crate::Configure;
use crate::configuration::Configuration;

/// Display all of the values for the database configurations.
#[derive(clap::Parser)]
#[command(name = "dbconfig:show")]
pub struct ConfigShow;

#[laravel::console::command]
impl ConfigShow {
    async fn handle(self, console: &mut Console) -> laravel::Result<u8> {
        let table = Configuration::table();

        if !laravel::db::default_connection()?
            .schema()
            .has_table(&table)
            .await?
        {
            console.error(format!(
                "The database configuration table `{table}` does not exist."
            ));

            return Ok(1);
        }

        let mut rows = Vec::new();

        for (key, value) in Configure::all_with_secrets().await? {
            Self::flatten(&key, &value, &mut rows);
        }

        console.line(table);
        console.table(["Key", "Value"], rows);

        Ok(0)
    }

    /// Flatten nested JSON values into dot-separated keys, the way PHP's `Arr::dot` does.
    fn flatten(prefix: &str, value: &Value, rows: &mut Vec<[String; 2]>) {
        match value {
            Value::Object(map) if !map.is_empty() => {
                for (key, value) in map {
                    Self::flatten(&format!("{prefix}.{key}"), value, rows);
                }
            }
            Value::Array(items) if !items.is_empty() => {
                for (index, value) in items.iter().enumerate() {
                    Self::flatten(&format!("{prefix}.{index}"), value, rows);
                }
            }
            Value::String(text) => rows.push([prefix.to_owned(), text.clone()]),
            other => rows.push([prefix.to_owned(), other.to_string()]),
        }
    }
}
