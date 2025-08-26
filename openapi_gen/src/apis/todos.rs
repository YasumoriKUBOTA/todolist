use async_trait::async_trait;
use axum::extract::*;
use axum_extra::extract::{CookieJar, Host};
use bytes::Bytes;
use http::Method;
use serde::{Deserialize, Serialize};

use crate::{models, types::*};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum CreateTodoResponse {
    /// Todo登録結果
    Status200_Todo
    (models::Todo)
    ,
    /// エラー
    Status0
    (models::Errors)
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum DeleteTodoResponse {
    /// No Content
    Status204_NoContent
    ,
    /// エラー
    Status0
    (models::Errors)
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum GetTodoResponse {
    /// Todo取得
    Status200_Todo
    (models::Todo)
    ,
    /// エラー
    Status0
    (models::Errors)
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum ListTodosResponse {
    /// Todo一覧取得
    Status200_Todo
    (models::Todos)
    ,
    /// エラー
    Status0
    (models::Errors)
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum UpdateTodoResponse {
    /// Todo更新結果
    Status200_Todo
    (models::Todo)
    ,
    /// エラー
    Status0
    (models::Errors)
}


/// Todos
#[async_trait]
#[allow(clippy::ptr_arg)]
pub trait Todos<E: std::fmt::Debug + Send + Sync + 'static = ()>: super::ErrorHandler<E> {
    /// CreateTodo - POST /todos
    async fn create_todo(
    &self,
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
            body: &models::CreateTodo,
    ) -> Result<CreateTodoResponse, E>;

    /// DeleteTodo - DELETE /todos/{id}
    async fn delete_todo(
    &self,
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
      path_params: &models::DeleteTodoPathParams,
    ) -> Result<DeleteTodoResponse, E>;

    /// GetTodo - GET /todos/{id}
    async fn get_todo(
    &self,
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
      path_params: &models::GetTodoPathParams,
    ) -> Result<GetTodoResponse, E>;

    /// ListTodos - GET /todos
    async fn list_todos(
    &self,
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
      query_params: &models::ListTodosQueryParams,
    ) -> Result<ListTodosResponse, E>;

    /// UpdateTodo - PUT /todos/{id}
    async fn update_todo(
    &self,
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
      path_params: &models::UpdateTodoPathParams,
            body: &models::UpdateTodo,
    ) -> Result<UpdateTodoResponse, E>;
}
