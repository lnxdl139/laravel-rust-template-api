use laravel::testing::prelude::*;
use app::queries::params::parse_query_string;

#[laravel::test]
async fn query_params_parsing_works(_app: Application) {
    let parsed = parse_query_string(Some("name=Ada&sort[]=id&filter[age][gt]=18"));
    assert_eq!(parsed.get("name").and_then(|v| v.as_scalar()), Some("Ada"));
    assert!(parsed.contains_key("sort"));
    assert!(parsed.contains_key("filter"));
}

#[laravel::test]
async fn operator_parsing_works(_app: Application) {
    use app::queries::operator::{Operator, OperatorExpression};
    let val = app::queries::params::QueryValue::Scalar("20".to_string());
    let exprs = OperatorExpression::parse(&val, None).expect("parse operator");
    assert_eq!(exprs[0].operator, Operator::Eq);
    assert_eq!(exprs[0].values, vec!["20".to_string()]);
}
