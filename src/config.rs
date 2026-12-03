use laravel::config::Env;

/// The package configuration, the counterpart of PHP's `config/laravel-dbconfig.php`.
///
/// Override it in your application's `with_config` callback:
///
/// ```ignore
/// config.section_mut::<dbconfig::DbConfigConfig>().disable_cache = true;
/// ```
#[derive(Debug, Clone)]
pub struct DbConfigConfig {
    /// The laravel-fileable collection that uploaded config files are stored in.
    pub upload_collection: UploadCollection,
    /// The tables that hold configuration options and their files. Set them before migrating.
    pub tables: Tables,
    /// Skip the cache and read the configuration table on every call.
    pub disable_cache: bool,
}

/// Where uploaded configuration files are stored.
#[derive(Debug, Clone)]
pub struct UploadCollection {
    pub path: String,
    pub default: String,
}

/// The table names used by the package.
#[derive(Debug, Clone)]
pub struct Tables {
    pub configurations: String,
    pub fileables: String,
}

impl DbConfigConfig {
    /// Read the configuration from the `DBCONFIG_*` environment variables.
    pub fn from_env(env: &Env) -> Self {
        let read = |name: &str, default: &str| env.get(name).unwrap_or_else(|| default.to_owned());

        Self {
            upload_collection: UploadCollection {
                path: read("DBCONFIG_UPLOAD_PATH", "storage/"),
                default: read("DBCONFIG_UPLOAD_DEFAULT", "default.png"),
            },
            tables: Tables {
                configurations: read("DBCONFIG_CONFIGURATIONS_TABLE", "configurations"),
                fileables: read("DBCONFIG_FILEABLES_TABLE", "fileables"),
            },
            disable_cache: matches!(
                read("DBCONFIG_DISABLE_CACHE", "false")
                    .to_lowercase()
                    .as_str(),
                "1" | "true" | "on" | "yes"
            ),
        }
    }
}
