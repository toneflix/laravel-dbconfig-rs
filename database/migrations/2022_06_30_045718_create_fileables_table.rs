use laravel::db::AnyTransaction;

use crate::DbConfigConfig;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let table = laravel::config().section::<DbConfigConfig>().tables.fileables.clone();

    tx.schema()
        .create(&table, |table| {
            table.id();
            table.nullable_morphs("fileable");
            table.text("description").nullable();
            table.string("model").nullable();
            table.string("file");
            table.string("fileable_collection").nullable();
            table.json("meta").nullable();
            table.timestamps();
        })
        .await
}
