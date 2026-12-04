use fileable::Collection;
use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::DbConfigConfig;
use crate::files::COLLECTION;

laravel::db::migrations!(fn migrations = "database/migrations");

/// Registers the configuration, migrations and `dbconfig:*` commands, and adds the `dbconfig`
/// collection to laravel-fileable.
///
/// Register `fileable::FileableServiceProvider` too, since file options are stored with it.
pub struct DbConfigServiceProvider;

impl ServiceProvider for DbConfigServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(DbConfigConfig::from_env(env));
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        crate::commands::register(app);
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let upload = app
            .config()
            .section::<DbConfigConfig>()
            .upload_collection
            .clone();
        let media = app.resolve::<fileable::Media>().await?;

        media.add_collection(
            COLLECTION,
            Collection::new(upload.path).default(upload.default),
        );

        Ok(())
    }
}
