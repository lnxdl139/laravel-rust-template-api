use std::collections::BTreeMap;

use super::params::QueryValue;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operator {
    Eq,
    Neq,
    Gt,
    Gte,
    Lt,
    Lte,
    In,
    Between,
    Null,
    NotNull,
}

impl Operator {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "eq",
            Self::Neq => "neq",
            Self::Gt => "gt",
            Self::Gte => "gte",
            Self::Lt => "lt",
            Self::Lte => "lte",
            Self::In => "in",
            Self::Between => "between",
            Self::Null => "null",
            Self::NotNull => "notnull",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "eq" => Some(Self::Eq),
            "neq" => Some(Self::Neq),
            "gt" => Some(Self::Gt),
            "gte" => Some(Self::Gte),
            "lt" => Some(Self::Lt),
            "lte" => Some(Self::Lte),
            "in" => Some(Self::In),
            "between" => Some(Self::Between),
            "null" => Some(Self::Null),
            "notnull" => Some(Self::NotNull),
            _ => None,
        }
    }

    pub const fn sql_operator(self) -> Option<&'static str> {
        match self {
            Self::Eq => Some("="),
            Self::Neq => Some("<>"),
            Self::Gt => Some(">"),
            Self::Gte => Some(">="),
            Self::Lt => Some("<"),
            Self::Lte => Some("<="),
            Self::In | Self::Between | Self::Null | Self::NotNull => None,
        }
    }

    pub const fn expected_value_count(self) -> Option<usize> {
        match self {
            Self::Null | Self::NotNull => Some(0),
            Self::Between => Some(2),
            Self::In => None,
            Self::Eq | Self::Neq | Self::Gt | Self::Gte | Self::Lt | Self::Lte => Some(1),
        }
    }

    pub const fn all() -> [Self; 10] {
        [
            Self::Eq,
            Self::Neq,
            Self::Gt,
            Self::Gte,
            Self::Lt,
            Self::Lte,
            Self::In,
            Self::Between,
            Self::Null,
            Self::NotNull,
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatorExpression {
    pub operator: Operator,
    pub values: Vec<String>,
}

impl OperatorExpression {
    pub fn parse(raw: &QueryValue, allowed_operators: Option<&[Operator]>) -> Option<Vec<Self>> {
        let expressions = match raw {
            QueryValue::Map(map) => Self::parse_map(map)?,
            QueryValue::Scalar(_) | QueryValue::List(_) => Self::parse_operator(Operator::Eq, raw)?,
        };

        if let Some(allowed) = allowed_operators {
            for expr in &expressions {
                if !allowed.contains(&expr.operator) {
                    return None;
                }
            }
        }

        Some(expressions)
    }

    fn parse_map(map: &BTreeMap<String, QueryValue>) -> Option<Vec<Self>> {
        if map.is_empty() {
            return None;
        }

        let mut expressions = Vec::new();
        for (key, value) in map {
            let op = Operator::parse(key)?;
            let parsed = Self::parse_operator(op, value)?;
            expressions.extend(parsed);
        }
        Some(expressions)
    }

    fn parse_operator(operator: Operator, value: &QueryValue) -> Option<Vec<Self>> {
        if operator.expected_value_count() == Some(0) {
            return Some(vec![Self {
                operator,
                values: Vec::new(),
            }]);
        }

        let values = Self::string_values(value)?;
        if values.is_empty() {
            return None;
        }

        if let Some(expected) = operator.expected_value_count()
            && values.len() != expected
        {
            return None;
        }

        Some(vec![Self { operator, values }])
    }

    fn string_values(value: &QueryValue) -> Option<Vec<String>> {
        match value {
            QueryValue::Scalar(s) => {
                let trimmed = s.trim();
                if trimmed.is_empty() {
                    return None;
                }
                Some(vec![trimmed.to_owned()])
            }
            QueryValue::List(items) => {
                let mut out = Vec::with_capacity(items.len());
                for item in items {
                    let QueryValue::Scalar(s) = item else {
                        return None;
                    };
                    let trimmed = s.trim();
                    if trimmed.is_empty() {
                        return None;
                    }
                    out.push(trimmed.to_owned());
                }
                Some(out)
            }
            QueryValue::Map(_) => None,
        }
    }
}
