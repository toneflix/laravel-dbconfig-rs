use laravel::console::{Console, clap};
use laravel::db::{self, col};

use crate::configuration::{Configuration, forget_cache};

/// Purge or remove configuration options from the database.
#[derive(clap::Parser)]
#[command(name = "dbconfig:purge")]
pub struct ConfigPurge {
    /// The key of a config option to delete (leave empty to purge the entire configuration table).
    key: Option<String>,
}

#[laravel::console::command]
impl ConfigPurge {
    async fn handle(self, console: &mut Console) -> laravel::Result<u8> {
        let table = Configuration::table();

        let message = match &self.key {
            Some(key) => format!("Are you sure you want to delete the `{key}` config option?"),
            None => format!(
                "You have not provided any configuration option key, do you want to purge the entire `{table}` table?"
            ),
        };

        if !console.confirm(message).await? {
            console.info("Action Cancelled.");

            return Ok(0);
        }

        if let Some(key) = &self.key {
            if !Configuration::exists(key).await? {
                console.error(format!("The `{key}` configuration option does not exist."));

                return Ok(1);
            }

            db::table(table.as_str())
                .filter(col("key").eq(key))
                .delete()
                .await?;
            console.info(format!(
                "The `{key}` configuration option has been removed."
            ));
        } else {
            db::table(table.as_str()).truncate().await?;
            console.info(format!(
                "The entire `{table}` table has been purged, you now have a clean slate! Chiiii!!!"
            ));
        }

        forget_cache().await?;

        Ok(0)
    }
}
