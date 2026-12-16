use laravel::http::{IntoResponse, Json, Response, StatusCode};
use serde::Serialize;
use serde_json::{json, Map, Value};

#[derive(Debug, Clone, Serialize)]
pub struct PaginationMeta {
    pub current_page: u64,
    pub per_page: u64,
    pub total: u64,
    pub last_page: u64,
}

impl PaginationMeta {
    pub fn from_total(page: u64, per_page: u64, total: u64) -> Self {
        let safe_per_page = per_page.clamp(1, 100);
        let safe_page = page.max(1);
        Self {
            current_page: safe_page,
            per_page: safe_per_page,
            total,
            last_page: total.div_ceil(safe_per_page).max(1),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ApiResource<T: Serialize> {
    pub data: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
    #[serde(skip)]
    status: StatusCode,
}

impl<T: Serialize> ApiResource<T> {
    pub fn make(data: T) -> Self {
        Self {
            data,
            meta: None,
            status: StatusCode::OK,
        }
    }

    pub fn created(data: T) -> Self {
        Self::make(data).with_status(StatusCode::CREATED)
    }

    pub fn with_status(mut self, status: StatusCode) -> Self {
        self.status = status;
        self
    }

    pub fn with_meta(mut self, entries: impl IntoIterator<Item = (impl Into<String>, Value)>) -> Self {
        let mut map = match self.meta.take() {
            Some(Value::Object(m)) => m,
            _ => Map::new(),
        };

        for (k, v) in entries {
            map.insert(k.into(), v);
        }

        self.meta = if map.is_empty() {
            None
        } else {
            Some(Value::Object(map))
        };
        self
    }
}

impl<T: Serialize> ApiResource<Vec<T>> {
    pub fn collection(items: Vec<T>) -> Self {
        Self::make(items)
    }

    pub fn collection_paginated(items: Vec<T>, pagination: PaginationMeta) -> Self {
        Self::make(items).with_meta([("pagination", json!(pagination))])
    }
}

impl<T: Serialize> IntoResponse for ApiResource<T> {
    fn into_response(self) -> Response {
        (self.status, Json(self)).into_response()
    }
}