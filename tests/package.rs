use dbconfig::{ConfigOption, Configure, DbConfigConfig, DbConfigServiceProvider};
use fileable::FileableServiceProvider;
use laravel::foundation::ApplicationBuilder;
use laravel::http::UploadedFile;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use laravel::validation::Valid;
use serde_json::{Value, json};

#[laravel::input]
#[validate(anyone)]
pub struct Upload {
    files: Vec<UploadedFile>,
}

pub async fn upload(Valid(form): Valid<Upload>) -> laravel::Result<laravel::http::Json<Value>> {
    let uploads: Vec<&UploadedFile> = form.files.iter().collect();
    let config = if uploads.len() == 1 {
        Configure::set_file("app_logo", uploads[0]).await?
    } else {
        Configure::set_files("gallery", &uploads).await?
    };

    Ok(laravel::http::Json(Value::Object(config)))
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", "sqlite://target/testing.sqlite?mode=rwc"),
        ])
        .with_providers(|providers| {
            providers.add(FileableServiceProvider);
            providers.add(DbConfigServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.post("/upload", upload);
            });
        })
        .refresh_database()
}

fn create() -> Application {
    configure().create()
}

async fn create_foo(app: &Application) {
    app.command(r#"dbconfig:create foo "Foo" bar string -f"#)
        .await
        .assert_successful();
}

#[laravel::test(app = create)]
async fn the_provider_reads_the_configuration_from_the_environment(app: Application) {
    let config = laravel::config().section::<DbConfigConfig>().clone();

    assert_eq!(config.tables.configurations, "configurations");
    assert_eq!(config.tables.fileables, "fileables");
    assert_eq!(config.upload_collection.path, "storage/");
    assert!(!config.disable_cache);
    drop(app);
}

#[laravel::test(app = create)]
async fn can_get_config_value_with_helper(app: Application) -> laravel::Result<()> {
    create_foo(&app).await;

    assert_eq!(dbconfig::get("foo").await?, Some(json!("bar")));

    Ok(())
}

#[laravel::test(app = create)]
async fn can_get_config_value_with_configure(app: Application) -> laravel::Result<()> {
    create_foo(&app).await;

    assert_eq!(Configure::get("foo").await?, Some(json!("bar")));
    assert_eq!(
        Configure::get_or("missing", "fallback").await?,
        json!("fallback")
    );

    Ok(())
}

#[laravel::test(app = create)]
async fn can_set_config_value_with_configure(app: Application) -> laravel::Result<()> {
    create_foo(&app).await;

    Configure::set([("foo", "baz")]).await?;

    assert_eq!(Configure::get("foo").await?, Some(json!("baz")));

    Ok(())
}

#[laravel::test(app = create)]
async fn setting_an_unknown_option_fails(app: Application) {
    let error = Configure::set([("nope", "baz")]).await.unwrap_err();

    assert!(
        error
            .to_string()
            .contains("nope is not a valid configuration option")
    );
    drop(app);
}

#[laravel::test(app = create)]
async fn can_get_all_config_as_a_map(app: Application) -> laravel::Result<()> {
    create_foo(&app).await;

    assert!(dbconfig::all().await?.contains_key("foo"));
    assert!(Configure::all().await?.contains_key("foo"));

    Ok(())
}

#[laravel::test(app = create)]
async fn can_set_boolean_as_a_config_value(app: Application) -> laravel::Result<()> {
    app.command(r#"dbconfig:create boo "Boo" 1 bool -f"#)
        .await
        .assert_successful();

    assert_eq!(Configure::get("boo").await?, Some(json!(true)));

    Configure::set([("boo", false)]).await?;

    assert_eq!(Configure::get("boo").await?, Some(json!(false)));

    Ok(())
}

#[laravel::test(app = create)]
async fn values_are_cast_by_type(app: Application) -> laravel::Result<()> {
    ConfigOption::new("limit", "Limit")
        .kind("integer")
        .value("12")
        .save()
        .await?;
    ConfigOption::new("rate", "Rate")
        .kind("float")
        .value(1.5)
        .save()
        .await?;
    ConfigOption::new("mail", "Mail")
        .kind("json")
        .value(json!({"from": "a@b.c"}))
        .save()
        .await?;

    assert_eq!(Configure::get("limit").await?, Some(json!(12)));
    assert_eq!(Configure::get("rate").await?, Some(json!(1.5)));
    assert_eq!(Configure::get("mail.from").await?, Some(json!("a@b.c")));
    drop(app);

    Ok(())
}

#[laravel::test(app = create)]
async fn secrets_are_left_out_unless_asked_for(app: Application) -> laravel::Result<()> {
    ConfigOption::new("api_key", "API Key")
        .value("secret")
        .secret(true)
        .save()
        .await?;

    assert!(!Configure::all().await?.contains_key("api_key"));
    assert_eq!(
        Configure::all_with_secrets().await?.get("api_key"),
        Some(&json!("secret"))
    );

    Configure::set([("api_key", dbconfig::value::SECRET_MASK)]).await?;

    assert_eq!(
        Configure::all_with_secrets().await?.get("api_key"),
        Some(&json!("secret"))
    );
    drop(app);

    Ok(())
}

#[laravel::test(app = create)]
async fn configs_can_be_cached(app: Application) -> laravel::Result<()> {
    create_foo(&app).await;

    assert!(!Configure::all().await?.is_empty());

    let cached: Option<serde_json::Value> = laravel::cache::get(dbconfig::CACHE_KEY).await?;

    assert_eq!(
        cached.and_then(|config| config.get("foo").cloned()),
        Some(json!("bar"))
    );

    Ok(())
}

#[laravel::test]
async fn configs_can_be_non_cached() -> laravel::Result<()> {
    let app = configure()
        .with_envs([("DBCONFIG_DISABLE_CACHE", "true")])
        .create();

    app.scope(async || {
        ConfigOption::new("foo", "Foo").value("bar").save().await?;

        assert!(!Configure::all().await?.is_empty());

        let cached: Option<serde_json::Value> = laravel::cache::get(dbconfig::CACHE_KEY).await?;

        assert!(cached.is_none());

        Ok(())
    })
    .await
}

#[laravel::test(app = create)]
async fn can_set_config_option_with_artisan(app: Application) {
    create_foo(&app).await;

    app.command("dbconfig:set")
        .expects_choice("What do you want to configure?", "foo".to_owned())
        .expects_question("What do you want to set as the value for foo?", "baz")
        .await
        .assert_successful()
        .assert_error_output_contains("New configuration value for `foo` is baz.");
}

#[laravel::test(app = create)]
async fn setting_an_invalid_value_with_artisan_fails(app: Application) {
    app.command(r#"dbconfig:create limit "Limit" 1 integer -f"#)
        .await
        .assert_successful();

    app.command("dbconfig:set limit abc")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("abc is not a valid integer value for limit");
}

#[laravel::test(app = create)]
async fn can_create_config_option_with_artisan(app: Application) {
    app.command("dbconfig:create")
        .expects_choice(
            "What type of value should this config expect?",
            "string".to_owned(),
        )
        .expects_question(
            "What should be the key for this config (snake_cased or whatever you like)?",
            "foo",
        )
        .expects_question("What should be the title for this config?", "Foo")
        .expects_question("What should be the default value for this config?", "bar")
        .expects_question("Add an optional hint?", "This is a hint")
        .expects_confirmation(
            "Are you sure you want to continue creating the foo config option?",
            true,
        )
        .await
        .assert_successful();
}

#[laravel::test(app = create)]
async fn can_show_default_type_list_if_user_enters_a_non_supported_type(app: Application) {
    app.command(r#"dbconfig:create foo "Foo" bar stringr"#)
        .expects_choice(
            "The type you provided `stringr` is not supported, choose from the list.",
            "string".to_owned(),
        )
        .expects_question("Add an optional hint?", "This is a fix")
        .expects_confirmation(
            "Are you sure you want to continue creating the foo config option?",
            true,
        )
        .await
        .assert_successful();
}

#[laravel::test(app = create)]
async fn will_ask_for_a_new_key_if_provided_key_is_taken(app: Application) {
    create_foo(&app).await;

    app.command("dbconfig:create")
        .expects_choice(
            "What type of value should this config expect?",
            "string".to_owned(),
        )
        .expects_question(
            "What should be the key for this config (snake_cased or whatever you like)?",
            "foo",
        )
        .expects_question(
            "This configuration key already exists and cannot be used, please enter another key.",
            "foobar",
        )
        .expects_question("What should be the title for this config?", "Foo")
        .expects_question("What should be the default value for this config?", "bar")
        .expects_question("Add an optional hint?", "This is a hint")
        .expects_confirmation(
            "Are you sure you want to continue creating the foobar config option?",
            true,
        )
        .await
        .assert_successful();
}

#[laravel::test(app = create)]
async fn can_delete_a_config_option_with_artisan(app: Application) -> laravel::Result<()> {
    create_foo(&app).await;

    assert_eq!(dbconfig::get("foo").await?, Some(json!("bar")));

    app.command("dbconfig:purge foo")
        .expects_confirmation(
            "Are you sure you want to delete the `foo` config option?",
            true,
        )
        .await
        .assert_successful();

    assert_eq!(dbconfig::get("foo").await?, None);

    Ok(())
}

#[laravel::test(app = create)]
async fn can_cancel_deleting_a_config_option_with_artisan(app: Application) -> laravel::Result<()> {
    create_foo(&app).await;

    app.command("dbconfig:purge foo")
        .expects_confirmation(
            "Are you sure you want to delete the `foo` config option?",
            false,
        )
        .await
        .assert_successful();

    assert_eq!(dbconfig::get("foo").await?, Some(json!("bar")));

    Ok(())
}

#[laravel::test(app = create)]
async fn can_purge_configuration_table_with_artisan(app: Application) -> laravel::Result<()> {
    create_foo(&app).await;

    app.command("dbconfig:purge")
        .expects_confirmation(
            "You have not provided any configuration option key, do you want to purge the entire `configurations` table?",
            true,
        )
        .await
        .assert_successful();

    assert!(dbconfig::all().await?.is_empty());

    Ok(())
}

#[laravel::test(app = create)]
async fn can_show_the_configuration_with_artisan(app: Application) -> laravel::Result<()> {
    ConfigOption::new("mail", "Mail")
        .kind("json")
        .value(json!({"from": "a@b.c"}))
        .save()
        .await?;

    app.command("dbconfig:show")
        .await
        .assert_successful()
        .assert_output_contains("mail.from")
        .assert_output_contains("a@b.c");

    Ok(())
}

#[laravel::test(app = create)]
async fn sync_reports_a_missing_seeder(app: Application) {
    app.command("dbconfig:sync")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("The configurations seeder was not found.");
}

#[laravel::test(app = create)]
async fn can_set_file_as_a_config_value(app: Application) -> laravel::Result<()> {
    let _disk = laravel::storage::fake("public")?;

    ConfigOption::new("app_logo", "App Logo")
        .kind("file")
        .save()
        .await?;

    let default = Configure::get("app_logo").await?.unwrap();

    assert!(default.as_str().unwrap().ends_with("default.png"));

    let config: Value = app
        .post("/upload")
        .attach("files[]", Attachment::fake_image("avatar.png", 10, 10))
        .await
        .assert_ok()
        .json();
    let logo = config["app_logo"].as_str().unwrap();

    assert!(logo.ends_with(".png"));
    assert!(logo.contains("/storage/"));

    Ok(())
}

#[laravel::test(app = create)]
async fn can_set_several_files_as_a_config_value(app: Application) -> laravel::Result<()> {
    let _disk = laravel::storage::fake("public")?;

    ConfigOption::new("gallery", "Gallery")
        .kind("files")
        .save()
        .await?;

    let config: Value = app
        .post("/upload")
        .attach("files[]", Attachment::fake_image("one.png", 10, 10))
        .attach("files[]", Attachment::fake_image("two.png", 10, 10))
        .await
        .assert_ok()
        .json();

    assert_eq!(config["gallery"].as_array().map(Vec::len), Some(2));

    Ok(())
}
