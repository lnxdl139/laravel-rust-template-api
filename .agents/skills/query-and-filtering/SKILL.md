---
name: query-and-filtering
description: Implements query specifications, filtering, sorting, field selection, and pagination in Laravel for Rust. Use when building list endpoints with filtering, sorting, search, or pagination support.
---

# Query, Filtering & Pagination

This module provides a flexible query specification system for list endpoints.

## 1. QuerySpec Definition

Define allowed filters, sorts, and fields in `src/queries/entities.rs`:

```rust
pub static USER_QUERY_SPEC: QuerySpec = QuerySpec {
    root_type: "users",
    fields: &["id", "name", "email", "status", "created_at", "updated_at"],
    filters: &[
        ("id", FilterKind::Exact),
        ("email", FilterKind::Exact),
        ("name", FilterKind::Partial),
        ("status", FilterKind::Exact),
        ("created_at", FilterKind::DateRange),
        ("search", FilterKind::Search { columns: &["name", "email"] }),
    ],
    sorts: &["id", "name", "email", "created_at", "updated_at"],
    includes: &["roles", "passkeys"],
    default_sort: "id",
    default_per_page: 15,
    max_per_page: 100,
    max_include_depth: 2,
};
```

### FilterKinds

- `Exact` → `=` comparison
- `Partial` → `LIKE %value%`
- `RelationExact` → joins a relation and compares
- `Operator` → allows user-specified operators (`eq`, `gt`, `lt`, etc.)
- `DateRange` → date comparisons with timezone handling
- `Search` → full-text search across multiple columns
- `Trashed` → with/only/active trashed records

## 2. Validating Query Parameters

```rust
use crate::queries::{QuerySpec, validate_request, ValidatedQuery};

pub async fn index(
    user: Authenticated<User>,
    request: Request,
) -> laravel::Result<Response> {
    let query = validate_request(&request, &USER_QUERY_SPEC, |name, val, errors| {
        // Custom validator for specific filters
        if name == "status" {
            match val.as_scalar() {
                Some("active" | "suspended") => {}
                _ => errors.add("filter.status", "Status must be active or suspended."),
            }
        }
    })?;

    // Apply query to model
    let (users, page_meta) = User::query()
        .apply_query(&query)
        .paginate(query.page, query.per_page)
        .await?;

    // Serialize with field selection
    let resources: Vec<_> = users.iter().map(|u| serialize_user(u, Some(&query))).collect();
    Ok(ApiResource::collection_paginated(resources, PaginationMeta::from_page_meta(page_meta)).into_response())
}
```

## 3. ValidatedQuery Structure

After validation, `ValidatedQuery` contains:

```rust
pub struct ValidatedQuery {
    pub page: u64,
    pub per_page: u64,
    pub cursor: Option<String>,
    pub pagination: PaginationMode,  // Page or Cursor
    pub sorts: Vec<SortSpec>,
    pub includes: BTreeSet<String>,
    pub selected_fields: BTreeMap<String, BTreeSet<String>>,
    pub filters: BTreeMap<String, FilterValue>,
}
```

## 4. Field Selection

Support `?fields[users]=id,name,email` to limit returned fields:

```rust
pub fn serialize_user(user: &User, query: Option<&ValidatedQuery>) -> Value {
    let mut map = Map::new();
    let keep = |field| query.map_or(true, |q| q.field_selected("users", field));

    map.insert("id".into(), json!(user.id));
    if keep("email") {
        map.insert("email".into(), json!(user.email));
    }
    if keep("status") {
        map.insert("status".into(), json!(user.status));
    }
    Value::Object(map)
}
```

## 5. Sorting

- Default sort is specified in `QuerySpec::default_sort`
- Users can override with `?sort[]=id&sort[]=-name` (negative prefix = descending)
- Invalid sort columns are rejected with a validation error

## 6. Filtering Examples

```
?filter[id]=1
?filter[status]=active
?filter[name]=john
?filter[created_at][gte]=2024-01-01&filter[created_at][lte]=2024-12-31
?filter[search]=john&filter[search][email]=john@example.com
?filter[trashed]=with
```

## 7. Pagination

### Page-based (default)

```
?page=2&per_page=20
```

Response includes pagination meta:

```json
{
  "data": [...],
  "meta": {
    "pagination": {
      "page": 2,
      "per_page": 20,
      "total": 100,
      "last_page": 5
    }
  }
}
```

### Cursor-based

```
?pagination=cursor&cursor=eyJ2YWx1ZXMiOls...
```

Use cursor pagination for very large datasets or when page numbers are impractical.

## 8. Includes (Eager Loading)

```
?include[]=roles&include[]=passkeys
```

- Includes are validated against `QuerySpec::includes`
- Nesting depth is limited by `max_include_depth`
- Eager load with `.with(...)` in the query

## 9. Conventions

1. **Always define a `QuerySpec`** for list endpoints
2. **Use `validate_request`** to parse and validate query parameters
3. **Apply field selection** in serialization to avoid leaking unwanted data
4. **Pair pagination with a deterministic sort** (include a unique tie-breaker like `id`)
5. **Reject unknown filters/sorts/fields** with clear validation errors
6. **Use `apply_query`** to build the typed query from `ValidatedQuery`
7. **Return `PaginationMeta`** in the response meta for client-side pagination

## 10. Testing Query Endpoints

```rust
#[laravel::test]
async fn user_can_filter_by_status(app: Application) {
    let user = User::factory().create().await.expect("create user");
    let suspended = User::factory().suspended().create().await.expect("create suspended user");
    let bearer = create_token(&user, TokenAbility::AccessApi).await;

    app.get("/api/manager/users?filter[status]=suspended")
        .header("Authorization", format!("Bearer {}", bearer))
        .await
        .assert_ok()
        .assert_json_path("data[0].id", suspended.id);
}
```
