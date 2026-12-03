use fileable::Media;
use laravel::container::Inject;
use laravel::db::{self, col, values};
use laravel::http::UploadedFile;
use laravel::stream::TryStreamExt;
use serde_json::{Value, json};

use crate::configuration::Configuration;
use crate::{DbConfigConfig, Error};

/// The laravel-fileable collection that configuration files are stored in.
pub const COLLECTION: &str = "dbconfig";

/// The `fileable_type` of a configuration's rows in the fileables table.
pub const MORPH_TYPE: &str = "configuration";

/// How many file rows are read per query.
const CHUNK_SIZE: u64 = 100;

/// A row of the fileables table.
#[derive(Debug, Clone, db::FromRow)]
pub struct Fileable {
    pub id: i64,
    pub file: String,
}

fn table() -> String {
    laravel::config()
        .section::<DbConfigConfig>()
        .tables
        .fileables
        .clone()
}

async fn media() -> laravel::Result<Inject<Media>> {
    fileable::media().await
}

/// The files stored for a configuration option, oldest first.
pub async fn files_of(config: &Configuration) -> laravel::Result<Vec<Fileable>> {
    let mut pages = db::table(table())
        .filter(col("fileable_type").eq(MORPH_TYPE) & col("fileable_id").eq(config.id))
        .chunk_by_id::<Fileable>(CHUNK_SIZE, "id");
    let mut files = Vec::new();

    while let Some(page) = pages.try_next().await? {
        files.extend(page);
    }

    Ok(files)
}

/// The URL of a `file` option, or the URLs of a `files` option.
///
/// A `file` option without a file returns the default media of the `default` collection.
pub async fn resolve(config: &Configuration) -> laravel::Result<Value> {
    let media = media().await?;
    let mut urls = Vec::new();

    for file in files_of(config).await? {
        urls.push(
            media
                .get_media(COLLECTION, Some(&file.file))
                .await
                .map_err(upload_error)?,
        );
    }

    if config.kind == "files" {
        return Ok(Value::from(urls));
    }

    match urls.into_iter().next() {
        Some(url) => Ok(Value::String(url)),
        None => Ok(Value::String(
            media.default_media("default").await.map_err(upload_error)?,
        )),
    }
}

/// Store uploaded files for an option, replacing its earlier files in order, and return the
/// JSON list of file row IDs that becomes the option's value.
pub async fn upload(config: &Configuration, uploads: &[&UploadedFile]) -> laravel::Result<String> {
    let media = media().await?;
    let existing = files_of(config).await?;
    let table = table();
    let meta = json!({ "type": "configuration", "key": config.key }).to_string();
    let mut ids = Vec::with_capacity(uploads.len());

    for (index, upload) in uploads.iter().enumerate() {
        let old = existing.get(index);
        let saved = media
            .save(COLLECTION, upload, old.map(|file| file.file.as_str()))
            .await
            .map_err(upload_error)?;

        let id = match old {
            Some(old) => {
                db::table(table.as_str())
                    .filter(col("id").eq(old.id))
                    .update(
                        values! { file: &saved.new_name, meta: &meta, updated_at: laravel::now() },
                    )
                    .await?;

                old.id
            }
            None => {
                let row = values! {
                    fileable_type: MORPH_TYPE,
                    fileable_id: config.id,
                    file: &saved.new_name,
                    fileable_collection: COLLECTION,
                    meta: &meta,
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                };

                db::table(table.as_str()).insert_get_id(row, "id").await?
            }
        };

        ids.push(id);
    }

    Ok(Value::from(ids).to_string())
}

fn upload_error(error: fileable::Error) -> laravel::Error {
    Error::Upload(error.to_string()).into()
}
