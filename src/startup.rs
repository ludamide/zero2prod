use crate::routes::{health_check, subscribe};
use actix_web::{
    App, HttpServer,
    dev::Server,
    web::{Data, resource},
};
use sqlx::PgPool;
use std::net::TcpListener;
use tracing_actix_web::TracingLogger;

pub fn run(listener: TcpListener, db_pool: PgPool) -> Result<Server, std::io::Error> {
    let db_pool = Data::new(db_pool);

    let server = HttpServer::new(move || {
        App::new()
            .wrap(TracingLogger::default())
            .service(resource("/health_check").get(health_check))
            .service(resource("/subscriptions").post(subscribe))
            .app_data(db_pool.clone())
    })
    .listen(listener)?
    .run();

    Ok(server)
}
