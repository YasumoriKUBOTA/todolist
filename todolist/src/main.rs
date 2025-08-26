use async_trait::async_trait;
use axum::{http::Method};
use axum_extra::extract::{CookieJar, Host};
use chrono::{Utc};
use openapi::{apis::{todos::{CreateTodoResponse, DeleteTodoResponse, GetTodoResponse, ListTodosResponse, Todos, UpdateTodoResponse}, ErrorHandler}, models::{self, CreateTodo, DeleteTodoPathParams, GetTodoPathParams, ListTodosQueryParams, Todo, UpdateTodo, UpdateTodoPathParams}, server::new};
use todolist::{establish_connection};

mod schema;
mod domains;
mod repository;

#[derive(Clone)]
struct ApiImpl { }

impl AsRef<ApiImpl> for ApiImpl {
    fn as_ref(&self) -> &ApiImpl {
        self
    }
}

fn convert_todo(domain: domains::Todo) -> Todo {
    return Todo{
        id: domain.id,
        title: domain.title,
        description: domain.description,
        start_at: domain.start_at.and_utc(),
        end_at: domain.end_at.and_utc(),
        created_at: domain.created_at.and_utc(),
        updated_at: domain.updated_at.and_utc(),
    };
}

#[async_trait]
impl ErrorHandler<()> for ApiImpl {}

#[async_trait]
impl Todos for ApiImpl {
    async fn get_todo(
    &self,
    _method: &Method,
    _host: &Host,
    _cookies: &CookieJar,
      path_params: &GetTodoPathParams,
    ) -> Result<GetTodoResponse, ()> {
        let id = path_params.id;
        let conn = &mut establish_connection();
        let result = repository::get(conn, id);
        let todo = convert_todo(result);
        Ok(GetTodoResponse::Status200_Todo(todo))
    }

    async fn list_todos(
    &self,
    _method: &Method,
    _host: &Host,
    _cookies: &CookieJar,
    query_params: &ListTodosQueryParams,
    ) -> Result<ListTodosResponse, ()> {
        let limit_opt = query_params.limit;
        let offset_opt = query_params.offset;
        let limit = match limit_opt {
            Some(i) => i as i64,
            None => 100,
        };
        let offset = match offset_opt {
            Some(i) => i as i64,
            None => 0
        };

        let conn = &mut establish_connection();
        let result = repository::list(conn, limit, offset);
        let todos = result.iter().map(|t| convert_todo(t.clone())).collect();
        Ok(ListTodosResponse::Status200_Todo(models::Todos { todos: todos, count: 0 }))
    }

    async fn create_todo(
    &self,
    _method: &Method,
    _host: &Host,
    _cookies: &CookieJar,
    body: &CreateTodo,
    ) -> Result<CreateTodoResponse, ()> {
        let todo = domains::Todo{
            id: 0,
            title: body.title.clone(),
            description: body.description.clone(),
            start_at: body.start_at.naive_utc(),
            end_at: body.end_at.naive_utc(),
            created_at: Utc::now().naive_utc(),
            updated_at: Utc::now().naive_utc(),
        };

        let conn = &mut establish_connection();
        let result = repository::insert(conn, todo);
        let todo = convert_todo(result);
        Ok(CreateTodoResponse::Status200_Todo(todo))
    }

    async fn update_todo(
    &self,
    _method: &Method,
    _host: &Host,
    _cookies: &CookieJar,
    path_params: &UpdateTodoPathParams,
    body: &UpdateTodo,
    ) -> Result<UpdateTodoResponse, ()> {
        let todo = domains::Todo{
            id: path_params.id,
            title: body.title.clone(),
            description: body.description.clone(),
            start_at: body.start_at.naive_utc(),
            end_at: body.end_at.naive_utc(),
            created_at: Utc::now().naive_utc(),
            updated_at: Utc::now().naive_utc(),
        };

        let conn = &mut establish_connection();
        let result = repository::update(conn, path_params.id, todo);
        let todo = convert_todo(result);
        Ok(UpdateTodoResponse::Status200_Todo(todo))
    }

    async fn delete_todo(
    &self,
    _method: &Method,
    _host: &Host,
    _cookies: &CookieJar,
    path_params: &DeleteTodoPathParams,
    ) -> Result<DeleteTodoResponse, ()> {
        let conn = &mut establish_connection();
        repository::delete(conn, path_params.id);
        Ok(DeleteTodoResponse::Status204_NoContent)
    }
}


#[tokio::main]
async fn main() {
    let router = new(ApiImpl{});
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await.unwrap();
    axum::serve(listener, router).await.unwrap();
}