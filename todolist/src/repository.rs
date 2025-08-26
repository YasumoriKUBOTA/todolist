use diesel::{ExpressionMethods, MysqlConnection, QueryDsl, RunQueryDsl};

use crate::domains;
use crate::schema::todos::dsl::*;

pub fn get(conn: &mut MysqlConnection, todo_id: i32) -> domains::Todo {
    let result = todos.find(todo_id).first::<domains::Todo>(conn).expect("find error");
    return result;
}
pub fn list(conn: &mut MysqlConnection, limit: i64, offset: i64) -> Vec<domains::Todo> {
   let result = todos.limit(limit).offset(offset).load::<domains::Todo>(conn).expect("list error");
    return result;
}

pub fn insert(conn: &mut MysqlConnection, domain: domains::Todo) -> domains::Todo {
    diesel::insert_into(todos).values(&domain).execute(conn).expect("insert insert");
    return domain;
}

pub fn update(conn: &mut MysqlConnection, todo_id: i32, domain: domains::Todo) -> domains::Todo {
    diesel::update(todos.find(todo_id)).set(domain).execute(conn).expect("update error");
    return get(conn,todo_id)
}

pub fn delete(conn: &mut MysqlConnection, todo_id: i32) {
    diesel::delete(todos.filter(id.eq(todo_id))).execute(conn).expect("delete error");
}

