use laravel::console::{Console, clap};
use laravel::container::Inject;
use laravel::db::Seeders;

/// Run the seeder that holds your configuration options, `configurations` by default.
#[derive(clap::Parser)]
#[command(name = "dbconfig:sync")]
pub struct ConfigSync {
    /// The seeder to run, defaults to `configurations`.
    seeder: Option<String>,
}

#[laravel::console::command]
impl ConfigSync {
    async fn handle(self, seeders: Inject<Seeders>, console: &mut Console) -> laravel::Result<u8> {
        let name = self.seeder.unwrap_or_else(|| "configurations".to_owned());

        let Ok(seeder) = seeders.find(Some(&name)) else {
            console.error(format!("The {name} seeder was not found."));

            return Ok(1);
        };

        (seeder.run)().await?;
        crate::configuration::forget_cache().await?;
        console.success("Syncing Complete.");

        Ok(0)
    }
}
