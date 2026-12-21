use app::queries::api_query::{FilterKind, QuerySpec, validate_params};
use laravel::testing::prelude::*;
use std::collections::BTreeMap;

#[laravel::test]
async fn query_validation_works(_app: Application) {
    let mut filters = BTreeMap::new();
    filters.insert(
        "name".to_string(),
        FilterKind::Exact {
            column: "name".to_string(),
        },
    );

    let spec = QuerySpec {
        root_type: "users",
        fields: BTreeMap::new(),
        filters,
        sorts: vec!["id".to_string(), "name".to_string()],
        includes: vec![],
        default_sort: "id".to_string(),
        default_per_page: 15,
        max_per_page: 100,
        max_include_depth: 3,
    };

    let params = parse_query_string(Some("page=2&per_page=20&sort[]=name&filter[name]=Ada"));
    let validated = validate_params(&params, &spec, |_, _, _| {}).expect("validate params");
    assert_eq!(validated.page, 2);
    assert_eq!(validated.per_page, 20);
    assert_eq!(validated.sorts[0].column, "name");
}

use app::queries::params::parse_query_string;
