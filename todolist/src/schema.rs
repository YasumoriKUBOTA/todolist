// @generated automatically by Diesel CLI.

diesel::table! {
    todos (id) {
        id -> Integer,
        #[max_length = 100]
        title -> Varchar,
        description -> Text,
        start_at -> Datetime,
        end_at -> Datetime,
        created_at -> Datetime,
        updated_at -> Datetime,
    }
}
