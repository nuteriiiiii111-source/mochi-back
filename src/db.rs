use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

#[derive(Serialize, Deserialize, sqlx::FromRow, PartialEq, Clone, Debug)]
pub struct Mochi {
    pub id: i32,
    pub cena: f32,
    pub tytul: String,
    pub liczba: i32,
    pub opis: String,
    pub zdjecie: String,
}
pub async fn all_mochi(State(pool): State<PgPool>) -> Json<Vec<Mochi>> {
    let produkty = sqlx::query_as::<_, Mochi>("SELECT * FROM mochi_test")
        .fetch_all(&pool)
        .await
        .expect("Błąd podczas zapytania");

    Json(produkty)
}
pub async fn mochi(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<Json<Mochi>, StatusCode> {
    sqlx::query_as::<_, Mochi>("SELECT * FROM mochi_test WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .map(|o| Json(o))
        .map_err(|_| StatusCode::BAD_GATEWAY)
}
pub async fn delete_mochi(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<StatusCode, StatusCode> {
    sqlx::query("DELETE FROM mochi_test WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .map(|res| {
            if res.rows_affected() > 0 {
                StatusCode::ACCEPTED
            } else {
                StatusCode::NOT_FOUND
            }
        })
        .map_err(|_| StatusCode::BAD_REQUEST)
}
pub async fn add_mochi(
    State(pool): State<PgPool>,
    Json(payload): Json<Mochi>,
) -> Result<StatusCode, StatusCode> {
    sqlx::query("INSERT INTO mochi_test (tytul, opis,cena,ilosc,zdjecie) VALUES ($1, $2,$3,$4,$5)")
        .bind(payload.tytul)
        .bind(payload.opis)
        .bind(payload.cena)
        .bind(payload.liczba)
        .bind(payload.zdjecie)
        .execute(&pool)
        .await
        .map(|_| StatusCode::CREATED)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
