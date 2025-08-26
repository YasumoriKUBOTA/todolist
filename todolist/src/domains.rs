use chrono::{NaiveDateTime};
use serde::{Deserialize, Serialize};
use diesel::prelude::*;

use crate::schema::todos;



#[derive(AsChangeset,Queryable,Insertable,Serialize,Deserialize,Clone, Debug)]
#[diesel(table_name = todos)]
pub struct Todo {
    pub id: i32,
    pub title: String,
    pub description: String,
    pub start_at: NaiveDateTime,
    pub end_at: NaiveDateTime,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}
