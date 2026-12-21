use laravel::http::{IntoResponse, Json, Response, StatusCode};
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::enums::PaginationType;
use crate::queries::PageMeta;

pub fn format_timestamp(ts: Timestamp) -> String {
    let secs = ts.as_second();
    let micros = (ts.subsec_nanosecond() / 1_000).clamp(0, 999_999);
    let dt = Timestamp::from_second(secs)
        .unwrap_or(ts)
        .to_zoned_datetime(laravel::time::tz::TimeZone::UTC);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:06}Z",
        dt.year(),
        dt.month(),
        dt.day(),
        dt.hour(),
        dt.minute(),
        dt.second(),
        micros
    )
}

pub fn format_opt_timestamp(ts: Option<Timestamp>) -> Option<String> {
    ts.map(format_timestamp)
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum PaginationMeta {
    Page {
        #[serde(rename = "type")]
        kind: PaginationType,
        current_page: u64,
        last_page: u64,
        per_page: u64,
        total: u64,
    },
    Cursor {
        #[serde(rename = "type")]
        kind: PaginationType,
        per_page: u64,
        next_cursor: Option<String>,
        prev_cursor: Option<String>,
    },
    Simple {
        #[serde(rename = "type")]
        kind: PaginationType,
        current_page: u64,
        per_page: u64,
        has_more: bool,
    },
}

impl PaginationMeta {
    pub fn from_total(page: u64, per_page: u64, total: u64) -> Self {
        let safe_per_page = per_page.clamp(1, 100);
        let safe_page = page.max(1);
        Self::Page {
            kind: PaginationType::Page,
            current_page: safe_page,
            last_page: total.div_ceil(safe_per_page).max(1),
            per_page: safe_per_page,
            total,
        }
    }

    pub fn from_page_meta(meta: PageMeta) -> Self {
        match meta {
            PageMeta::Page {
                current_page,
                last_page,
                per_page,
                total,
            } => Self::Page {
                kind: PaginationType::Page,
                current_page,
                last_page,
                per_page,
                total,
            },
            PageMeta::Cursor {
                per_page,
                next_cursor,
                prev_cursor,
            } => Self::Cursor {
                kind: PaginationType::Cursor,
                per_page,
                next_cursor,
                prev_cursor,
            },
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

    #[must_use]
    pub fn with_status(mut self, status: StatusCode) -> Self {
        self.status = status;
        self
    }

    #[must_use]
    pub fn with_meta(mut self, entries: impl IntoIterator<Item = (impl Into<String>, Value)>) -> Self {
        let mut map = match self.meta.take() {
            Some(Value::Object(m)) => m,
            _ => Map::new(),
        };

        for (k, v) in entries {
            map.insert(k.into(), v);
        }

        self.meta = if map.is_empty() { None } else { Some(Value::Object(map)) };
        self
    }
}

impl<T: Serialize> ApiResource<Vec<T>> {
    pub fn collection(items: Vec<T>) -> Self {
        Self::make(items)
    }

    pub fn collection_paginated(items: Vec<T>, pagination: &PaginationMeta) -> Self {
        Self::make(items).with_meta([("pagination", json!(pagination))])
    }
}

impl<T: Serialize> IntoResponse for ApiResource<T> {
    fn into_response(self) -> Response {
        (self.status, Json(self)).into_response()
    }
}

pub trait IntoApiResource: Serialize + Sized {
    fn into_resource(self) -> ApiResource<Self> {
        ApiResource::make(self)
    }
}
