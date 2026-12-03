use laravel::db::AnyTransaction;

use crate::DbConfigConfig;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let table = laravel::config().section::<DbConfigConfig>().tables.configurations.clone();

    tx.schema()
        .create(&table, |table| {
            table.id();
            table.string("key").unique();
            table.string("title").nullable();
            table.string("type").default("string");
            table.string("group").default("main");
            table.text("value").nullable();
            table.integer("count").nullable();
            table.integer("max").nullable();
            table.integer("col").nullable().default(12);
            table.string("hint").nullable();
            table.boolean("autogrow").default(false);
            table.boolean("secret").default(false);
            table.json("choices").nullable();
            table.timestamps();
        })
        .await
}
