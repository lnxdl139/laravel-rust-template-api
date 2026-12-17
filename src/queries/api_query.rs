use std::collections::{BTreeMap, BTreeSet};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::db::Condition;
use laravel::db::col;
use laravel::http::Request;
use laravel::time::Timestamp as JiffTimestamp;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, DateTime};
use laravel::time::tz::TimeZone;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use super::operator::{Operator, OperatorExpression};
use super::params::{QueryValue, parse_query_string};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaginationMode {
    Page,
    Cursor,
}

#[derive(Debug, Clone)]
pub enum FilterKind {
    Exact {
        column: String,
    },
    Partial {
        column: String,
    },
    RelationExact {
        relation: String,
        column: String,
    },
    Operator {
        column: String,
        allowed: Option<Vec<Operator>>,
    },
    DateRange {
        column: String,
    },
    Search {
        columns: Vec<String>,
    },
    Trashed,
}

#[derive(Debug, Clone)]
pub struct QuerySpec {
    pub root_type: &'static str,
    pub fields: BTreeMap<String, Vec<String>>,
    pub filters: BTreeMap<String, FilterKind>,
    pub sorts: Vec<String>,
    pub includes: Vec<String>,
    pub default_sort: String,
    pub default_per_page: u64,
    pub max_per_page: u64,
    pub max_include_depth: usize,
}

impl QuerySpec {
    pub fn allow_include_with_count(&mut self, relation: &str) {
        self.includes.push(relation.to_owned());
        self.includes.push(format!("{relation}Count"));
        self.includes.push(format!("{relation}Exists"));
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedQuery {
    pub page: u64,
    pub per_page: u64,
    pub cursor: Option<String>,
    pub pagination: PaginationMode,
    pub sorts: Vec<SortSpec>,
    pub includes: BTreeSet<String>,
    pub selected_fields: BTreeMap<String, BTreeSet<String>>,
    pub filters: BTreeMap<String, FilterValue>,
}

impl ValidatedQuery {
    pub fn uses_cursor(&self) -> bool {
        self.cursor.is_some() || self.pagination == PaginationMode::Cursor
    }

    pub fn includes(&self, name: &str) -> bool {
        self.includes.contains(name)
    }

    pub fn field_selected(&self, resource_type: &str, field: &str) -> bool {
        let Some(fields) = self.selected_fields.get(resource_type) else {
            return true;
        };
        fields.contains(field)
    }

    pub fn trashed_mode(&self) -> TrashedMode {
        match self.filters.get("trashed") {
            Some(FilterValue::Single(v)) if v == "with" => TrashedMode::With,
            Some(FilterValue::Single(v)) if v == "only" => TrashedMode::Only,
            _ => TrashedMode::ActiveOnly,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrashedMode {
    ActiveOnly,
    With,
    Only,
}

#[derive(Debug, Clone)]
pub struct SortSpec {
    pub column: String,
    pub descending: bool,
}

#[derive(Debug, Clone)]
pub enum FilterValue {
    Single(String),
    Many(Vec<String>),
    Expressions(Vec<OperatorExpression>),
    DateExpressions(Vec<DateExpression>),
}

#[derive(Debug, Clone)]
pub struct DateExpression {
    pub operator: Operator,
    pub instants: Vec<(Timestamp, Timestamp)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncodedCursor {
    pub values: Vec<String>,
    pub id: u64,
    pub prev: bool,
}

impl EncodedCursor {
    pub fn encode(&self) -> String {
        let json = serde_json::to_vec(self).unwrap_or_default();
        URL_SAFE_NO_PAD.encode(json)
    }

    pub fn decode(raw: &str) -> Option<Self> {
        let bytes = URL_SAFE_NO_PAD.decode(raw).ok()?;
        serde_json::from_slice(&bytes).ok()
    }
}

pub fn validate_request(
    request: &Request,
    spec: &QuerySpec,
    extra_filter_validator: impl Fn(&str, &QueryValue, &mut InvalidInput),
) -> Result<ValidatedQuery, InvalidInput> {
    let params = parse_query_string(request.uri().query());
    validate_params(&params, spec, extra_filter_validator)
}

pub fn validate_params(
    params: &BTreeMap<String, QueryValue>,
    spec: &QuerySpec,
    extra_filter_validator: impl Fn(&str, &QueryValue, &mut InvalidInput),
) -> Result<ValidatedQuery, InvalidInput> {
    let mut errors = InvalidInput::new();

    let page = match params.get("page") {
        None => 1,
        Some(QueryValue::Scalar(s)) => match s.parse::<u64>() {
            Ok(p) if p >= 1 => p,
            _ => {
                errors.add("page", "The page field must be at least 1.");
                1
            }
        },
        Some(_) => {
            errors.add("page", "The page field must be an integer.");
            1
        }
    };

    let per_page = match params.get("per_page") {
        None => spec.default_per_page,
        Some(QueryValue::Scalar(s)) => match s.parse::<u64>() {
            Ok(n) if (1..=spec.max_per_page).contains(&n) => n,
            Ok(_) => {
                errors.add(
                    "per_page",
                    format!("The per page field must be between 1 and {}.", spec.max_per_page),
                );
                spec.default_per_page
            }
            Err(_) => {
                errors.add("per_page", "The per page field must be an integer.");
                spec.default_per_page
            }
        },
        Some(_) => {
            errors.add("per_page", "The per page field must be an integer.");
            spec.default_per_page
        }
    };

    let cursor = match params.get("cursor") {
        None => None,
        Some(QueryValue::Scalar(s)) if !s.trim().is_empty() => Some(s.trim().to_owned()),
        Some(QueryValue::Scalar(_)) => None,
        Some(_) => {
            errors.add("cursor", "The cursor field must be a string.");
            None
        }
    };

    let pagination = match params.get("pagination") {
        None => PaginationMode::Page,
        Some(QueryValue::Scalar(s)) if s == "page" => PaginationMode::Page,
        Some(QueryValue::Scalar(s)) if s == "cursor" => PaginationMode::Cursor,
        Some(_) => {
            errors.add("pagination", "The selected pagination is invalid.");
            PaginationMode::Page
        }
    };

    let mut sorts = Vec::new();
    if let Some(raw_sort) = params.get("sort") {
        match raw_sort.into_array_items() {
            None => {
                errors.add(
                    "sort",
                    "The sort parameter must be an array, e.g. sort[]=-id&sort[]=name.",
                );
            }
            Some(items) => {
                for item in items {
                    let Some(s) = item.as_scalar() else {
                        errors.add("sort", "Each sort item must be a string.");
                        continue;
                    };
                    let col_name = s.strip_prefix('-').unwrap_or(s);
                    if !spec.sorts.iter().any(|allowed| allowed == col_name) {
                        errors.add(
                            "sort",
                            format!(
                                "The sort {} is not allowed. Allowed sorts: {}.",
                                s,
                                describe(&spec.sorts)
                            ),
                        );
                    } else {
                        sorts.push(SortSpec {
                            column: col_name.to_owned(),
                            descending: s.starts_with('-'),
                        });
                    }
                }
            }
        }
    }

    if sorts.is_empty() {
        let descending = spec.default_sort.starts_with('-');
        let column = spec
            .default_sort
            .strip_prefix('-')
            .unwrap_or(&spec.default_sort)
            .to_owned();
        sorts.push(SortSpec { column, descending });
    }

    let mut includes = BTreeSet::new();
    if let Some(raw_include) = params.get("include") {
        match raw_include.into_array_items() {
            None => {
                errors.add(
                    "include",
                    "The include parameter must be an array, e.g. include[]=roles.",
                );
            }
            Some(items) => {
                for item in items {
                    let Some(s) = item.as_scalar() else {
                        errors.add("include", "Each include item must be a string.");
                        continue;
                    };
                    let depth = s.matches('.').count() + 1;
                    if depth > spec.max_include_depth {
                        errors.add(
                            "include",
                            format!(
                                "The include {} exceeds the maximum depth of {}.",
                                s, spec.max_include_depth
                            ),
                        );
                        continue;
                    }
                    if !spec.includes.iter().any(|allowed| allowed == s) {
                        errors.add(
                            "include",
                            format!(
                                "The include {} is not allowed. Allowed includes: {}.",
                                s,
                                describe(&spec.includes)
                            ),
                        );
                    } else {
                        includes.insert(s.to_owned());
                    }
                }
            }
        }
    }

    let mut selected_fields = BTreeMap::new();
    if let Some(raw_fields) = params.get("fields") {
        match raw_fields.as_map() {
            None => {
                errors.add(
                    "fields",
                    "The fields parameter must be an array keyed by type, e.g. fields[users][]=id.",
                );
            }
            Some(map) => {
                for (resource_type, columns) in map {
                    let key = format!("fields.{resource_type}");
                    let Some(allowed_cols) = spec.fields.get(resource_type) else {
                        let allowed_types: Vec<String> = spec.fields.keys().cloned().collect();
                        errors.add(
                            key,
                            format!(
                                "The field type {} is not allowed. Allowed types: {}.",
                                resource_type,
                                describe(&allowed_types)
                            ),
                        );
                        continue;
                    };
                    let Some(items) = columns.into_array_items() else {
                        errors.add(
                            key,
                            format!(
                                "The fields[{resource_type}] parameter must be an array, e.g. fields[{resource_type}][]=id."
                            ),
                        );
                        continue;
                    };
                    let mut chosen = BTreeSet::new();
                    let mut unknown = Vec::new();
                    for item in items {
                        let Some(col_name) = item.as_scalar() else {
                            errors.add(&key, "Each field must be a string.");
                            continue;
                        };
                        if !allowed_cols.iter().any(|c| c == col_name) {
                            unknown.push(col_name.to_owned());
                        } else {
                            chosen.insert(col_name.to_owned());
                        }
                    }
                    if !unknown.is_empty() {
                        errors.add(
                            key,
                            format!(
                                "The field(s) {} are not allowed for {}. Allowed fields: {}.",
                                unknown.join(", "),
                                resource_type,
                                describe(allowed_cols)
                            ),
                        );
                    } else if !chosen.is_empty() {
                        chosen.insert("id".to_owned());
                        selected_fields.insert(resource_type.clone(), chosen);
                    }
                }
            }
        }
    }

    let mut filters = BTreeMap::new();
    if let Some(raw_filters) = params.get("filter") {
        match raw_filters.as_map() {
            None => {
                errors.add("filter", "The filter parameter must be an array.");
            }
            Some(map) => {
                let allowed_filter_names: Vec<String> = spec.filters.keys().cloned().collect();
                for (name, val) in map {
                    let key = format!("filter.{name}");
                    let Some(kind) = spec.filters.get(name) else {
                        errors.add(
                            key,
                            format!(
                                "The filter {} is not allowed. Allowed filters: {}.",
                                name,
                                describe(&allowed_filter_names)
                            ),
                        );
                        continue;
                    };

                    extra_filter_validator(name, val, &mut errors);

                    match kind {
                        FilterKind::Exact { .. } | FilterKind::Partial { .. } | FilterKind::RelationExact { .. } => {
                            if let Some(parsed) = parse_scalar_or_flat_list(val) {
                                filters.insert(name.clone(), parsed);
                            } else {
                                errors.add(key, format!("The {name} filter must be a string or a list of strings."));
                            }
                        }
                        FilterKind::Trashed => match val.as_scalar() {
                            Some("with" | "only") => {
                                filters.insert(name.clone(), FilterValue::Single(val.as_scalar().unwrap().to_owned()));
                            }
                            _ => {
                                errors.add(key, format!("The {name} filter must be one of: with, only."));
                            }
                        },
                        FilterKind::Search { .. } => match val.as_scalar() {
                            Some(s) if s.chars().count() <= 255 => {
                                filters.insert(name.clone(), FilterValue::Single(s.to_owned()));
                            }
                            _ => {
                                errors.add(
                                    key,
                                    format!("The {name} filter must be a string of at most 255 characters."),
                                );
                            }
                        },
                        FilterKind::Operator { allowed, .. } => {
                            match OperatorExpression::parse(val, allowed.as_deref()) {
                                Some(exprs) => {
                                    filters.insert(name.clone(), FilterValue::Expressions(exprs));
                                }
                                None => {
                                    let ops: Vec<&str> = allowed
                                        .as_deref()
                                        .unwrap_or(&Operator::all())
                                        .iter()
                                        .map(|o| o.as_str())
                                        .collect();
                                    errors.add(
                                        key,
                                        format!(
                                            "The {name} filter must be a value or an operator map such as {name}[op]=value, with op in: {}.",
                                            ops.join(", ")
                                        ),
                                    );
                                }
                            }
                        }
                        FilterKind::DateRange { .. } => match parse_date_expressions(val) {
                            Some(exprs) => {
                                filters.insert(name.clone(), FilterValue::DateExpressions(exprs));
                            }
                            None => {
                                errors.add(
                                    key,
                                    format!(
                                        "The {name} filter must be a date (Y-m-d or ISO 8601) or an operator map such as {name}[gte]=date."
                                    ),
                                );
                            }
                        },
                    }
                }
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(ValidatedQuery {
        page,
        per_page,
        cursor,
        pagination,
        sorts,
        includes,
        selected_fields,
        filters,
    })
}

fn parse_scalar_or_flat_list(val: &QueryValue) -> Option<FilterValue> {
    match val {
        QueryValue::Scalar(s) => Some(FilterValue::Single(s.clone())),
        QueryValue::List(_) | QueryValue::Map(_) => {
            let items = val.into_array_items()?;
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(item.as_scalar()?.to_owned());
            }
            Some(FilterValue::Many(out))
        }
    }
}

fn parse_date_expressions(raw: &QueryValue) -> Option<Vec<DateExpression>> {
    let exprs = OperatorExpression::parse(raw, None)?;
    let mut out = Vec::with_capacity(exprs.len());

    for expr in exprs {
        let mut instants = Vec::with_capacity(expr.values.len());
        for v in &expr.values {
            instants.push(parse_date_range_bounds(v)?);
        }
        out.push(DateExpression {
            operator: expr.operator,
            instants,
        });
    }

    Some(out)
}

fn parse_date_range_bounds(value: &str) -> Option<(Timestamp, Timestamp)> {
    if is_date_only(value) {
        let date: Date = value.parse().ok()?;
        let start_dt = date.at(0, 0, 0, 0);
        let end_dt = date.at(23, 59, 59, 999_999_000);
        let start = start_dt.to_zoned_datetime(TimeZone::UTC).ok()?.timestamp();
        let end = end_dt.to_zoned_datetime(TimeZone::UTC).ok()?.timestamp();
        return Some((start, end));
    }

    if let Ok(ts) = value.parse::<JiffTimestamp>() {
        return Some((ts, ts));
    }

    if let Ok(dt) = value.parse::<DateTime>() {
        let ts = dt.to_zoned_datetime(TimeZone::UTC).ok()?.timestamp();
        return Some((ts, ts));
    }

    if let Some(normalized) = value.strip_suffix('Z')
        && let Ok(dt) = normalized.parse::<DateTime>()
    {
        let ts = dt.to_zoned_datetime(TimeZone::UTC).ok()?.timestamp();
        return Some((ts, ts));
    }

    None
}

fn is_date_only(value: &str) -> bool {
    value.len() == 10
        && value.as_bytes()[4] == b'-'
        && value.as_bytes()[7] == b'-'
        && value
            .bytes()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
}

fn describe(values: &[String]) -> String {
    if values.is_empty() {
        "none".to_owned()
    } else {
        values.join(", ")
    }
}

pub fn apply_date_expressions(column: &str, exprs: &[DateExpression]) -> Option<Condition> {
    let mut combined: Option<Condition> = None;

    for expr in exprs {
        let cond = match expr.operator {
            Operator::Null => col(column).is_null(),
            Operator::NotNull => col(column).is_not_null(),
            Operator::Eq => {
                let (s, e) = expr.instants[0];
                col(column).between(s, e)
            }
            Operator::Neq => {
                let (s, e) = expr.instants[0];
                col(column).lt(s) | col(column).gt(e)
            }
            Operator::Gt => col(column).gt(expr.instants[0].1),
            Operator::Gte => col(column).ge(expr.instants[0].0),
            Operator::Lt => col(column).lt(expr.instants[0].0),
            Operator::Lte => col(column).le(expr.instants[0].1),
            Operator::Between => {
                let s = expr.instants[0].0;
                let e = expr.instants[1].1;
                col(column).between(s, e)
            }
            Operator::In => {
                let mut or_cond: Option<Condition> = None;
                for &(s, e) in &expr.instants {
                    let c = col(column).between(s, e);
                    or_cond = Some(match or_cond {
                        Some(acc) => acc | c,
                        None => c,
                    });
                }
                or_cond?
            }
        };

        combined = Some(match combined {
            Some(acc) => acc & cond,
            None => cond,
        });
    }

    combined
}

pub fn apply_search(columns: &[String], term: &str) -> Option<Condition> {
    let trimmed = term.trim();
    if trimmed.is_empty() || columns.is_empty() {
        return None;
    }

    let mut cond: Option<Condition> = None;
    for column in columns {
        let c = col(column.as_str()).contains(trimmed);
        cond = Some(match cond {
            Some(acc) => acc | c,
            None => c,
        });
    }
    cond
}
