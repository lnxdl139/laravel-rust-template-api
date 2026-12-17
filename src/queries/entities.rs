use std::collections::BTreeMap;

use laravel::db::{self, Condition, col};
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;

use super::api_query::{
    FilterKind, FilterValue, QuerySpec, TrashedMode, ValidatedQuery, apply_date_expressions, apply_search,
};
use super::params::QueryValue;
use crate::enums::{AuthGuard, ManagerRole, TokenAbility, UserStatus};
use crate::models::{Account, Manager, Passkey, PersonalAccessToken, Role, TrustedDevice, User};

pub fn user_query_spec() -> QuerySpec {
    let mut fields = BTreeMap::new();
    fields.insert(
        "users".to_owned(),
        vec![
            "id",
            "name",
            "email",
            "status",
            "email_verified_at",
            "last_login_at",
            "created_at",
            "updated_at",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    );

    let mut filters = BTreeMap::new();
    filters.insert(
        "id".to_owned(),
        FilterKind::Exact {
            column: "id".to_owned(),
        },
    );
    filters.insert(
        "name".to_owned(),
        FilterKind::Partial {
            column: "name".to_owned(),
        },
    );
    filters.insert(
        "email".to_owned(),
        FilterKind::Exact {
            column: "email".to_owned(),
        },
    );
    filters.insert(
        "status".to_owned(),
        FilterKind::Exact {
            column: "status".to_owned(),
        },
    );
    filters.insert(
        "last_login_at".to_owned(),
        FilterKind::DateRange {
            column: "last_login_at".to_owned(),
        },
    );
    filters.insert("trashed".to_owned(), FilterKind::Trashed);
    filters.insert(
        "created_at".to_owned(),
        FilterKind::DateRange {
            column: "created_at".to_owned(),
        },
    );
    filters.insert(
        "search".to_owned(),
        FilterKind::Search {
            columns: vec!["name".to_owned(), "email".to_owned()],
        },
    );

    QuerySpec {
        root_type: "users",
        fields,
        filters,
        sorts: vec!["id", "name", "created_at", "last_login_at"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        includes: Vec::new(),
        default_sort: "-id".to_owned(),
        default_per_page: 15,
        max_per_page: 100,
        max_include_depth: 3,
    }
}

pub fn validate_user_status_filter(name: &str, val: &QueryValue, errors: &mut InvalidInput) {
    if name != "status" {
        return;
    }

    let valid = match val {
        QueryValue::Scalar(s) => UserStatus::values().contains(&s.as_str()),
        QueryValue::List(_) | QueryValue::Map(_) => val.into_array_items().is_some_and(|items| {
            items
                .iter()
                .all(|item| item.as_scalar().is_some_and(|s| UserStatus::values().contains(&s)))
        }),
    };

    if !valid {
        errors.add("filter.status", "The selected filter.status is invalid.");
    }
}

pub fn manager_query_spec() -> QuerySpec {
    let mut fields = BTreeMap::new();
    fields.insert(
        "managers".to_owned(),
        vec![
            "id",
            "name",
            "email",
            "status",
            "email_verified_at",
            "last_login_at",
            "created_at",
            "updated_at",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    );
    fields.insert("roles".to_owned(), vec!["id".to_owned(), "name".to_owned()]);

    let mut filters = BTreeMap::new();
    filters.insert(
        "id".to_owned(),
        FilterKind::Exact {
            column: "id".to_owned(),
        },
    );
    filters.insert(
        "name".to_owned(),
        FilterKind::Partial {
            column: "name".to_owned(),
        },
    );
    filters.insert(
        "email".to_owned(),
        FilterKind::Exact {
            column: "email".to_owned(),
        },
    );
    filters.insert(
        "status".to_owned(),
        FilterKind::Exact {
            column: "status".to_owned(),
        },
    );
    filters.insert(
        "last_login_at".to_owned(),
        FilterKind::DateRange {
            column: "last_login_at".to_owned(),
        },
    );
    filters.insert("trashed".to_owned(), FilterKind::Trashed);
    filters.insert(
        "created_at".to_owned(),
        FilterKind::DateRange {
            column: "created_at".to_owned(),
        },
    );
    filters.insert(
        "search".to_owned(),
        FilterKind::Search {
            columns: vec!["name".to_owned(), "email".to_owned()],
        },
    );
    filters.insert(
        "roles.name".to_owned(),
        FilterKind::RelationExact {
            relation: "roles".to_owned(),
            column: "name".to_owned(),
        },
    );

    let mut spec = QuerySpec {
        root_type: "managers",
        fields,
        filters,
        sorts: vec!["id", "name", "created_at", "last_login_at"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        includes: Vec::new(),
        default_sort: "-id".to_owned(),
        default_per_page: 15,
        max_per_page: 100,
        max_include_depth: 3,
    };
    spec.allow_include_with_count("roles");
    spec
}

pub fn validate_manager_filters(name: &str, val: &QueryValue, errors: &mut InvalidInput) {
    validate_user_status_filter(name, val, errors);

    if name == "roles.name" {
        let valid = match val {
            QueryValue::Scalar(s) => ManagerRole::values().contains(&s.as_str()),
            QueryValue::List(_) | QueryValue::Map(_) => val.into_array_items().is_some_and(|items| {
                items
                    .iter()
                    .all(|item| item.as_scalar().is_some_and(|s| ManagerRole::values().contains(&s)))
            }),
        };

        if !valid {
            errors.add("filter.roles.name", "The selected filter.roles.name is invalid.");
        }
    }
}

pub fn session_query_spec() -> QuerySpec {
    QuerySpec {
        root_type: "personal_access_tokens",
        fields: BTreeMap::new(),
        filters: BTreeMap::new(),
        sorts: vec!["created_at".to_owned()],
        includes: Vec::new(),
        default_sort: "-id".to_owned(),
        default_per_page: 15,
        max_per_page: 100,
        max_include_depth: 3,
    }
}

pub fn passkey_query_spec() -> QuerySpec {
    let mut fields = BTreeMap::new();
    fields.insert(
        "passkeys".to_owned(),
        vec!["id", "name", "last_used_at", "created_at"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
    );

    QuerySpec {
        root_type: "passkeys",
        fields,
        filters: BTreeMap::new(),
        sorts: vec!["id", "name", "last_used_at", "created_at"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        includes: Vec::new(),
        default_sort: "-id".to_owned(),
        default_per_page: 15,
        max_per_page: 100,
        max_include_depth: 3,
    }
}

pub fn trusted_device_query_spec() -> QuerySpec {
    let mut fields = BTreeMap::new();
    fields.insert(
        "trusted_devices".to_owned(),
        vec![
            "id",
            "name",
            "ip_address",
            "user_agent",
            "last_used_at",
            "expires_at",
            "created_at",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    );

    QuerySpec {
        root_type: "trusted_devices",
        fields,
        filters: BTreeMap::new(),
        sorts: vec!["id", "name", "last_used_at", "expires_at", "created_at"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        includes: Vec::new(),
        default_sort: "-id".to_owned(),
        default_per_page: 15,
        max_per_page: 100,
        max_include_depth: 3,
    }
}

pub struct UserQuery;

impl UserQuery {
    pub async fn list(q: &ValidatedQuery) -> laravel::Result<QueryPage<User>> {
        let mut builder = User::query();

        match q.trashed_mode() {
            TrashedMode::ActiveOnly => {
                builder = builder.filter(User::deleted_at.is_null());
            }
            TrashedMode::Only => {
                builder = builder.filter(User::deleted_at.is_not_null());
            }
            TrashedMode::With => {}
        }

        if let Some(cond) = build_common_filters(q, None).await? {
            builder = builder.filter(cond);
        }

        for sort in &q.sorts {
            let order = if sort.descending {
                col(&sort.column).desc()
            } else {
                col(&sort.column).asc()
            };
            builder = builder.order_by(order);
        }

        if !q.sorts.iter().any(|s| s.column == "id") {
            builder = builder.order_by(User::id.asc());
        }

        execute_paginated(builder, q, |u| u.id).await
    }

    pub async fn find_or_fail(id: u64, trashed: TrashedMode) -> laravel::Result<User> {
        let mut builder = User::query().filter(User::id.eq(id));
        match trashed {
            TrashedMode::ActiveOnly => builder = builder.filter(User::deleted_at.is_null()),
            TrashedMode::Only => builder = builder.filter(User::deleted_at.is_not_null()),
            TrashedMode::With => {}
        }
        builder.first_or_fail().await
    }
}

pub struct ManagerQuery;

impl ManagerQuery {
    pub async fn list(q: &ValidatedQuery) -> laravel::Result<QueryPage<(Manager, Option<Vec<Role>>, Option<u64>)>> {
        let mut builder = Manager::query();

        match q.trashed_mode() {
            TrashedMode::ActiveOnly => {
                builder = builder.filter(Manager::deleted_at.is_null());
            }
            TrashedMode::Only => {
                builder = builder.filter(Manager::deleted_at.is_not_null());
            }
            TrashedMode::With => {}
        }

        let role_filter_ids = resolve_role_filter_manager_ids(q).await?;
        if let Some(ref ids) = role_filter_ids
            && ids.is_empty()
        {
            return Ok(QueryPage::empty(q));
        }

        if let Some(cond) = build_common_filters(q, role_filter_ids.as_deref()).await? {
            builder = builder.filter(cond);
        }

        for sort in &q.sorts {
            let order = if sort.descending {
                col(&sort.column).desc()
            } else {
                col(&sort.column).asc()
            };
            builder = builder.order_by(order);
        }

        if !q.sorts.iter().any(|s| s.column == "id") {
            builder = builder.order_by(Manager::id.asc());
        }

        let page = execute_paginated(builder, q, |m| m.id).await?;
        let include_roles = q.includes("roles");
        let include_count = q.includes("rolesCount");

        let mut enriched = Vec::with_capacity(page.items.len());
        for manager in page.items {
            let roles = if include_roles {
                Some(manager.roles().await?)
            } else {
                None
            };
            let count = if include_count {
                if let Some(ref r) = roles {
                    Some(r.len() as u64)
                } else {
                    Some(manager.roles().await?.len() as u64)
                }
            } else {
                None
            };
            enriched.push((manager, roles, count));
        }

        Ok(QueryPage {
            items: enriched,
            pagination: page.pagination,
        })
    }

    pub async fn find_or_fail(id: u64, trashed: TrashedMode) -> laravel::Result<Manager> {
        let mut builder = Manager::query().filter(Manager::id.eq(id));
        match trashed {
            TrashedMode::ActiveOnly => builder = builder.filter(Manager::deleted_at.is_null()),
            TrashedMode::Only => builder = builder.filter(Manager::deleted_at.is_not_null()),
            TrashedMode::With => {}
        }
        builder.first_or_fail().await
    }
}

pub struct SessionQuery;

#[derive(Debug, Clone)]
pub struct SessionItem {
    pub token: PersonalAccessToken,
    pub last_active_at: Option<Timestamp>,
}

impl SessionQuery {
    pub async fn list(owner: &Account, q: &ValidatedQuery) -> laravel::Result<QueryPage<SessionItem>> {
        let now = laravel::now().timestamp();
        let mut builder = PersonalAccessToken::query().filter(
            PersonalAccessToken::tokenable_type.eq(owner.morph_type())
                & PersonalAccessToken::tokenable_id.eq(owner.id())
                & PersonalAccessToken::abilities.eq(TokenAbility::RefreshToken.json_array())
                & (PersonalAccessToken::expires_at.is_null() | PersonalAccessToken::expires_at.gt(now)),
        );

        for sort in &q.sorts {
            let order = if sort.descending {
                col(&sort.column).desc()
            } else {
                col(&sort.column).asc()
            };
            builder = builder.order_by(order);
        }

        if !q.sorts.iter().any(|s| s.column == "id") {
            builder = builder.order_by(PersonalAccessToken::id.asc());
        }

        let page = execute_paginated(builder, q, |t| t.id).await?;
        let mut items = Vec::with_capacity(page.items.len());

        for token in page.items {
            let max_access: Option<Timestamp> = PersonalAccessToken::query()
                .filter(PersonalAccessToken::refresh_token_id.eq(token.id))
                .max(PersonalAccessToken::last_used_at)
                .await?;

            let last_active_at = match (max_access, token.last_used_at) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (Some(a), None) => Some(a),
                (None, Some(b)) => Some(b),
                (None, None) => None,
            };

            items.push(SessionItem { token, last_active_at });
        }

        Ok(QueryPage {
            items,
            pagination: page.pagination,
        })
    }

    pub async fn find_or_fail(owner: &Account, session_id: u64) -> laravel::Result<PersonalAccessToken> {
        let now = laravel::now().timestamp();
        PersonalAccessToken::query()
            .filter(
                PersonalAccessToken::id.eq(session_id)
                    & PersonalAccessToken::tokenable_type.eq(owner.morph_type())
                    & PersonalAccessToken::tokenable_id.eq(owner.id())
                    & PersonalAccessToken::abilities.eq(TokenAbility::RefreshToken.json_array())
                    & (PersonalAccessToken::expires_at.is_null() | PersonalAccessToken::expires_at.gt(now)),
            )
            .first_or_fail()
            .await
    }
}

pub struct PasskeyQuery;

impl PasskeyQuery {
    pub async fn list(user: &User, q: &ValidatedQuery) -> laravel::Result<QueryPage<Passkey>> {
        let mut builder = Passkey::query().filter(Passkey::user_id.eq(user.id));

        for sort in &q.sorts {
            let order = if sort.descending {
                col(&sort.column).desc()
            } else {
                col(&sort.column).asc()
            };
            builder = builder.order_by(order);
        }

        if !q.sorts.iter().any(|s| s.column == "id") {
            builder = builder.order_by(Passkey::id.asc());
        }

        execute_paginated(builder, q, |p| p.id).await
    }

    pub async fn find_or_fail(user: &User, passkey_id: u64) -> laravel::Result<Passkey> {
        Passkey::query()
            .filter(Passkey::id.eq(passkey_id) & Passkey::user_id.eq(user.id))
            .first_or_fail()
            .await
    }
}

pub struct TrustedDeviceQuery;

impl TrustedDeviceQuery {
    pub async fn list(owner: &Account, q: &ValidatedQuery) -> laravel::Result<QueryPage<TrustedDevice>> {
        let mut builder = TrustedDevice::query().filter(
            TrustedDevice::authenticatable_type.eq(owner.morph_type())
                & TrustedDevice::authenticatable_id.eq(owner.id()),
        );

        for sort in &q.sorts {
            let order = if sort.descending {
                col(&sort.column).desc()
            } else {
                col(&sort.column).asc()
            };
            builder = builder.order_by(order);
        }

        if !q.sorts.iter().any(|s| s.column == "id") {
            builder = builder.order_by(TrustedDevice::id.asc());
        }

        execute_paginated(builder, q, |d| d.id).await
    }

    pub async fn find_or_fail(owner: &Account, device_id: u64) -> laravel::Result<TrustedDevice> {
        TrustedDevice::query()
            .filter(
                TrustedDevice::id.eq(device_id)
                    & TrustedDevice::authenticatable_type.eq(owner.morph_type())
                    & TrustedDevice::authenticatable_id.eq(owner.id()),
            )
            .first_or_fail()
            .await
    }
}

#[derive(Debug, Clone)]
pub enum PageMeta {
    Page {
        current_page: u64,
        last_page: u64,
        per_page: u64,
        total: u64,
    },
    Cursor {
        per_page: u64,
        next_cursor: Option<String>,
        prev_cursor: Option<String>,
    },
}

pub struct QueryPage<T> {
    pub items: Vec<T>,
    pub pagination: PageMeta,
}

impl<T> QueryPage<T> {
    pub fn empty(q: &ValidatedQuery) -> Self {
        let pagination = if q.uses_cursor() {
            PageMeta::Cursor {
                per_page: q.per_page,
                next_cursor: None,
                prev_cursor: None,
            }
        } else {
            PageMeta::Page {
                current_page: q.page,
                last_page: 1,
                per_page: q.per_page,
                total: 0,
            }
        };
        Self {
            items: Vec::new(),
            pagination,
        }
    }
}

async fn execute_paginated<M>(
    builder: db::Builder<M>,
    q: &ValidatedQuery,
    get_id: impl Fn(&M) -> u64,
) -> laravel::Result<QueryPage<M>>
where
    M: laravel::model::Model + Send + Sync + 'static,
{
    if q.uses_cursor() {
        let mut all = builder.get().await?;
        let offset = match q.cursor.as_deref().and_then(|c| c.parse::<u64>().ok()) {
            Some(after_id) => all
                .iter()
                .position(|item| get_id(item) == after_id)
                .map(|pos| pos + 1)
                .unwrap_or(0),
            None => 0,
        };

        let per_page = q.per_page as usize;
        let has_prev = offset > 0;
        let prev_cursor = if has_prev {
            Some(get_id(&all[offset - 1]).to_string())
        } else {
            None
        };

        let slice_end = (offset + per_page).min(all.len());
        let has_next = slice_end < all.len();
        let items: Vec<M> = all.drain(offset..slice_end).collect();
        let next_cursor = if has_next {
            items.last().map(|item| get_id(item).to_string())
        } else {
            None
        };

        return Ok(QueryPage {
            items,
            pagination: PageMeta::Cursor {
                per_page: q.per_page,
                next_cursor,
                prev_cursor,
            },
        });
    }

    let total = builder.clone().count().await?;
    let last_page = total.div_ceil(q.per_page).max(1);
    let offset = (q.page.saturating_sub(1)) * q.per_page;
    let items = builder.limit(q.per_page).offset(offset).get().await?;

    Ok(QueryPage {
        items,
        pagination: PageMeta::Page {
            current_page: q.page,
            last_page,
            per_page: q.per_page,
            total,
        },
    })
}

async fn resolve_role_filter_manager_ids(q: &ValidatedQuery) -> laravel::Result<Option<Vec<u64>>> {
    let Some(FilterValue::Single(role_name)) = q.filters.get("roles.name") else {
        let Some(FilterValue::Many(role_names)) = q.filters.get("roles.name") else {
            return Ok(None);
        };
        let role_ids: Vec<u64> = Role::query()
            .filter(Role::name.is_in(role_names) & Role::guard_name.eq(AuthGuard::Manager.as_str()))
            .pluck(Role::id)
            .await?;
        if role_ids.is_empty() {
            return Ok(Some(Vec::new()));
        }
        let ids: Vec<u64> = db::table("model_has_roles")
            .filter(col("model_type").eq(Manager::MORPH_TYPE) & col("role_id").is_in(&role_ids))
            .pluck("model_id")
            .await?;
        return Ok(Some(ids));
    };

    let role_ids: Vec<u64> = Role::query()
        .filter(Role::name.eq(role_name) & Role::guard_name.eq(AuthGuard::Manager.as_str()))
        .pluck(Role::id)
        .await?;
    if role_ids.is_empty() {
        return Ok(Some(Vec::new()));
    }
    let ids: Vec<u64> = db::table("model_has_roles")
        .filter(col("model_type").eq(Manager::MORPH_TYPE) & col("role_id").is_in(&role_ids))
        .pluck("model_id")
        .await?;
    Ok(Some(ids))
}

async fn build_common_filters(q: &ValidatedQuery, restrict_ids: Option<&[u64]>) -> laravel::Result<Option<Condition>> {
    let mut combined: Option<Condition> = None;

    if let Some(ids) = restrict_ids {
        let c = col("id").is_in(ids);
        combined = Some(c);
    }

    for (name, val) in &q.filters {
        let cond = match (name.as_str(), val) {
            ("id", FilterValue::Single(v)) => {
                let parsed = v.parse::<u64>().unwrap_or(0);
                Some(col("id").eq(parsed))
            }
            ("id", FilterValue::Many(vs)) => {
                let parsed: Vec<u64> = vs.iter().filter_map(|v| v.parse::<u64>().ok()).collect();
                Some(col("id").is_in(&parsed))
            }
            ("name", FilterValue::Single(v)) => Some(col("name").contains(v)),
            ("name", FilterValue::Many(vs)) => {
                let mut c: Option<Condition> = None;
                for v in vs {
                    let next = col("name").contains(v);
                    c = Some(match c {
                        Some(acc) => acc | next,
                        None => next,
                    });
                }
                c
            }
            ("email", FilterValue::Single(v)) => Some(col("email").eq(v)),
            ("email", FilterValue::Many(vs)) => Some(col("email").is_in(vs)),
            ("status", FilterValue::Single(v)) => Some(col("status").eq(v)),
            ("status", FilterValue::Many(vs)) => Some(col("status").is_in(vs)),
            ("last_login_at", FilterValue::DateExpressions(exprs)) => apply_date_expressions("last_login_at", exprs),
            ("created_at", FilterValue::DateExpressions(exprs)) => apply_date_expressions("created_at", exprs),
            ("search", FilterValue::Single(term)) => apply_search(&["name".to_owned(), "email".to_owned()], term),
            _ => None,
        };

        if let Some(c) = cond {
            combined = Some(match combined {
                Some(acc) => acc & c,
                None => c,
            });
        }
    }

    Ok(combined)
}
