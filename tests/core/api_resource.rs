use app::http::resources::{ApiResource, PaginationMeta};
use http_body_util::BodyExt;
use laravel::http::{IntoResponse, Response, StatusCode, header};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug, Serialize, PartialEq)]
struct Item {
    id: i64,
    name: &'static str,
}

fn item() -> Item {
    Item { id: 7, name: "Ada" }
}

async fn decode(response: Response) -> (StatusCode, Option<String>, Value) {
    let status = response.status();
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let bytes = response
        .into_http()
        .into_body()
        .collect()
        .await
        .expect("resource body")
        .to_bytes();
    let body = serde_json::from_slice(&bytes).expect("resource body is json");

    (status, content_type, body)
}

#[tokio::test]
async fn make_returns_the_data_envelope_without_meta() {
    let (status, content_type, body) = decode(ApiResource::make(item()).into_response()).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(content_type.as_deref(), Some("application/json"));
    assert_eq!(body, json!({ "data": { "id": 7, "name": "Ada" } }));
}

#[tokio::test]
async fn created_uses_201_and_still_omits_meta() {
    let (status, _, body) = decode(ApiResource::created(item()).into_response()).await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body, json!({ "data": { "id": 7, "name": "Ada" } }));
}

#[tokio::test]
async fn with_status_replaces_the_default_status() {
    let (status, _, body) = decode(
        ApiResource::make(item())
            .with_status(StatusCode::ACCEPTED)
            .into_response(),
    )
    .await;

    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(body, json!({ "data": { "id": 7, "name": "Ada" } }));
}

#[tokio::test]
async fn with_meta_adds_an_object_and_merges_later_entries() {
    let (status, _, body) = decode(
        ApiResource::make(item())
            .with_meta([("resource", json!("items"))])
            .with_meta([("version", json!(1))])
            .into_response(),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({
            "data": { "id": 7, "name": "Ada" },
            "meta": { "resource": "items", "version": 1 }
        })
    );
}

#[tokio::test]
async fn empty_meta_stays_absent_and_a_non_object_is_replaced() {
    let (status, _, body) = decode(
        ApiResource::make(item())
            .with_meta([] as [(&str, serde_json::Value); 0])
            .into_response(),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "data": { "id": 7, "name": "Ada" } }));

    let mut resource = ApiResource::make(item());
    resource.meta = Some(json!(["stale"]));
    let (_, _, body) = decode(resource.with_meta([("kept", json!(true))]).into_response()).await;

    assert_eq!(
        body,
        json!({
            "data": { "id": 7, "name": "Ada" },
            "meta": { "kept": true }
        })
    );
}

#[tokio::test]
async fn a_collection_wraps_the_list() {
    let (_, _, body) = decode(ApiResource::collection(vec![item()]).into_response()).await;

    assert_eq!(body, json!({ "data": [{ "id": 7, "name": "Ada" }] }));
}

#[tokio::test]
async fn a_paginated_collection_puts_pagination_in_meta() {
    let pagination = PaginationMeta::from_total(2, 10, 25);
    let (status, _, body) = decode(
        ApiResource::collection_paginated(vec![item()], &pagination)
            .with_meta([("resource", json!("items"))])
            .into_response(),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({
            "data": [{ "id": 7, "name": "Ada" }],
            "meta": {
                "pagination": {
                    "type": "page",
                    "current_page": 2,
                    "per_page": 10,
                    "total": 25,
                    "last_page": 3
                },
                "resource": "items"
            }
        })
    );
}

#[test]
fn pagination_clamps_the_page_size_and_always_has_a_last_page() {
    fn page_fields(meta: &PaginationMeta) -> Option<(u64, u64, u64, u64)> {
        match meta {
            PaginationMeta::Page {
                kind: _,
                current_page,
                last_page,
                per_page,
                total,
            } => Some((*current_page, *per_page, *total, *last_page)),
            _ => None,
        }
    }

    let empty = PaginationMeta::from_total(0, 0, 0);
    assert_eq!(page_fields(&empty), Some((1, 1, 0, 1)));

    let capped = PaginationMeta::from_total(1, 500, 100);
    assert_eq!(
        page_fields(&capped),
        Some((1, 100, 100, 1)),
        "clamped page size yields last_page = ceil(100/100)"
    );

    let next = PaginationMeta::from_total(4, 100, 101);
    assert_eq!(page_fields(&next), Some((4, 100, 101, 2)));
}
