# Laravel DbConfig for Rust

A [Laravel Rust](https://laravel.com/rust) package that configures your application with database entries, with support for arrays and files. It's the Rust port of [toneflix/laravel-dbconfig](https://github.com/toneflix/laravel-dbconfig), with the same tables, commands, value casting and cache.

## Requirements

- Rust 1.99 or newer
- `laravel-rust` 0.1 with a database driver
- [`laravel-fileable`](https://github.com/toneflix/laravel-fileable-rs), which stores file options

## Installation

```shell
cargo add laravel-dbconfig laravel-fileable
```

Register both providers in `src/app.rs`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(fileable::FileableServiceProvider);
        providers.add(dbconfig::DbConfigServiceProvider);
    })
```

The package's migrations run with your application's, so run them once:

```shell
laravel migrate
```

## Configuration

Set these in `.env`, or change `dbconfig::DbConfigConfig` in `with_config`. Set the table names before you migrate.

| Variable | Default | PHP config key |
| --- | --- | --- |
| `DBCONFIG_CONFIGURATIONS_TABLE` | `configurations` | `tables.configurations` |
| `DBCONFIG_FILEABLES_TABLE` | `fileables` | `tables.fileables` |
| `DBCONFIG_DISABLE_CACHE` | `false` | `disable_cache` |
| `DBCONFIG_UPLOAD_PATH` | `storage/` | `upload_collection.path` |
| `DBCONFIG_UPLOAD_DEFAULT` | `default.png` | `upload_collection.default` |

```rust
.with_config(|config, _| {
    config.section_mut::<dbconfig::DbConfigConfig>().disable_cache = true;
})
```

## Usage

### Creating options

Create options from the command line with `dbconfig:create`, or in code with `ConfigOption`. Saving an option with an existing key replaces it, as PHP's `updateOrCreate` does:

```rust
use dbconfig::ConfigOption;

ConfigOption::new("app_name", "App Name").value("Toneflix").save().await?;
ConfigOption::new("api_key", "API Key").secret(true).save().await?;
ConfigOption::new("mail", "Mail").kind("json").value(serde_json::json!({ "from": "hi@toneflix.ng" })).save().await?;
```

To seed many options, write a `#[seeder]` named `configurations` that calls `ConfigOption::sync([...])`, then run it with `dbconfig:sync`.

### Reading options

Values are `serde_json::Value`, cast by the option's type. Dots reach into JSON values:

```rust
let name = dbconfig::get("app_name").await?;                 // Some(Value::String("Toneflix"))
let from = dbconfig::get("mail.from").await?;
let theme = dbconfig::get_or("theme", "light").await?;
let all = dbconfig::all().await?;                             // every option except secrets
let everything = dbconfig::all_with_secrets().await?;
```

### Updating options

```rust
dbconfig::set([("app_name", "Toneflix Code")]).await?;
```

Setting a secret to `dbconfig::value::SECRET_MASK` (`***********`) keeps its stored value, so a form can send the mask back unchanged.

### Files

`file` and `files` options store uploads with laravel-fileable in the `dbconfig` collection. Reading them returns the file's URL, or a list of URLs:

```rust
use dbconfig::Configure;
use laravel::http::UploadedFile;

pub async fn update_logo(logo: &UploadedFile) -> laravel::Result<()> {
    Configure::set_file("app_logo", logo).await?;

    Ok(())
}
```

A `file` option without a file returns the default media of the `default` collection.

### PHP to Rust

| PHP | Rust |
| --- | --- |
| `dbconfig('key')`, `Configure::config('key')` | `dbconfig::get("key")`, `Configure::get("key")` |
| `dbconfig('key', $default)` | `dbconfig::get_or("key", default)` |
| `dbconfig()` | `dbconfig::all()` |
| `dbconfig(loadSecret: true)` | `dbconfig::all_with_secrets()` |
| `dbconfig(['key' => 'value'])` | `dbconfig::set([("key", "value")])` |
| `dbconfig(['logo' => $file])` | `Configure::set_file("logo", &file)` / `Configure::set_files(..)` |
| `Configuration::build()` | `Configuration::build(false)` |
| `Configuration::updateOrCreate(...)` | `ConfigOption::new(..).save()` |
| `Configuration::upsert(...)` in a seeder | `ConfigOption::sync([...])` |

## Commands

| Command | Does |
| --- | --- |
| `dbconfig:create {key?} {title?} {value?} {type?} {hint?} {choices*} {-g group} {-s} {-f} {-c cols} {-m max}` | Creates an option, asking for anything missing |
| `dbconfig:set {option?} {value?}` | Sets an option's value, checked against its type |
| `dbconfig:show` | Shows every option, secrets included |
| `dbconfig:purge {key?}` | Deletes an option, or every option |
| `dbconfig:sync {seeder?}` | Runs the `configurations` seeder, or the one you name |

## Differences from the PHP package

- The `dbconfig()` helper takes one argument of several kinds in PHP. Rust has a function for each use: `get`, `get_or`, `all`, `all_with_secrets` and `set`.
- There's nothing to publish. Configuration comes from `DBCONFIG_*` variables or `with_config`, and the migrations run with your application's. Rust migrations only run forward, so there's no `down`.
- `dbconfig:sync` runs a `#[seeder]` function by name (`configurations` by default) instead of a seeder class, and the package ships no factory or seeder to publish. Use `ConfigOption::sync` inside your seeder.
- JSON lists are stored as lists. PHP's `JSON_FORCE_OBJECT` turned them into objects keyed `"0"`, `"1"` and so on.
- `float` options read back as floats. PHP cast them to whole numbers on read.
- `dbconfig:set` accepts `textarea` and `float` options, and `0` for whole-number options. PHP rejected those.
- A `files` upload replaces the option's earlier files in order. PHP reused the first file row for every upload.
- The value column is `text` instead of `string`, so long JSON values fit.
- HTTP request behaviour isn't ported: the `hide-secret` query flag and the type renames on `POST` and `PUT` requests. Mask secrets with `SECRET_MASK` in your own response if you need to.
- Missing options return `Error::NotFound` on set. PHP failed with a null model error.
- The cache uses your default store under the same key, `laravel-dbconfig.configurations::build`, for ten years instead of forever, and is cleared on every write.
- There's no `about` command entry.
- The configuration is read in pages of 500 rows, so a large table never loads at once.

## Publishing

The crate needs a database driver to build on its own, so `cargo publish` runs with `--features sqlite`. Applications choose their own driver through `laravel-rust`. The `postgres`, `mysql` and `sqlite` features forward to it.

## Testing

```shell
cargo test
```

The tests use SQLite and a fake public disk.

## License

MIT. See [LICENSE.md](LICENSE.md).
