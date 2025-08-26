use std::env;

use diesel::{Connection, MysqlConnection};
use dotenv::dotenv;

extern crate diesel;
extern crate dotenv;

pub fn establish_connection() -> MysqlConnection {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");
    return MysqlConnection::establish(&database_url)
        .expect(&format!("Error connecting to {}", database_url));
}