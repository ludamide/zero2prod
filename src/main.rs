use sqlx::postgres::PgPoolOptions;
use sqlx::{Connection, PgConnection};
use std::net::TcpListener;
use zero2prod::{
    configuration::get_configuration,
    startup::run,
    telemetry::{get_subscriber, init_subscriber},
};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let subscriber = get_subscriber("zero2prod".into(), "info".into(), std::io::stdout);
    init_subscriber(subscriber);

    let configuration = get_configuration().expect("Failed to read configuration.");

    println!(
        "APP_DATABASE__HOST={:?}",
        std::env::var("APP_DATABASE__HOST")
    );
    let db = &configuration.database;
    println!(
        "DB host={} port={} db={}",
        db.host, db.port, db.database_name
    );
    match PgConnection::connect_with(&db.with_db()).await {
        Ok(_) => println!("Conexión a Postgres correcta"),
        Err(e) => eprintln!("Error de conexión: {e:?}"),
    }

    let connection_pool = PgPoolOptions::new()
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect_lazy_with(configuration.database.with_db());

    let address = format!(
        "{}:{}",
        configuration.application.host, configuration.application.port
    );
    let listener = TcpListener::bind(address)?;
    run(listener, connection_pool)?.await?;

    Ok(())
}
