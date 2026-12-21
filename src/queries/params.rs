use std::collections::BTreeMap;

/// PHP/QS-style query parameter representation so `sort[]=id`, `fields[users][]=id`, and
/// `filter[created_at][gte]=2026-01-01` are distinguished strictly from flat strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryValue {
    Scalar(String),
    List(Vec<QueryValue>),
    Map(BTreeMap<String, QueryValue>),
}

impl QueryValue {
    pub fn as_scalar(&self) -> Option<&str> {
        match self {
            Self::Scalar(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&[QueryValue]> {
        match self {
            Self::List(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_map(&self) -> Option<&BTreeMap<String, QueryValue>> {
        match self {
            Self::Map(map) => Some(map),
            _ => None,
        }
    }

    /// Treats a numeric-keyed map (`{"0": "a", "1": "b"}`) as a list when checking array inputs.
    pub fn into_array_items(&self) -> Option<Vec<&QueryValue>> {
        match self {
            Self::List(items) => Some(items.iter().collect()),
            Self::Map(map) => {
                let mut indexed: Vec<(usize, &QueryValue)> = Vec::with_capacity(map.len());
                for (k, v) in map {
                    let idx = k.parse::<usize>().ok()?;
                    indexed.push((idx, v));
                }
                indexed.sort_by_key(|(idx, _)| *idx);
                Some(indexed.into_iter().map(|(_, v)| v).collect())
            }
            Self::Scalar(_) => None,
        }
    }
}

pub fn parse_query_string(raw: Option<&str>) -> BTreeMap<String, QueryValue> {
    let mut root = BTreeMap::new();
    let Some(raw) = raw.filter(|q| !q.is_empty()) else {
        return root;
    };

    for (raw_key, raw_val) in url::form_urlencoded::parse(raw.as_bytes()) {
        let segments = parse_key_segments(&raw_key);
        if segments.is_empty() {
            continue;
        }
        insert_segments(&mut root, &segments, raw_val.into_owned());
    }

    root
}

#[derive(Debug, Clone)]
enum Segment {
    Key(String),
    Push,
}

fn parse_key_segments(key: &str) -> Vec<Segment> {
    let Some(first_bracket) = key.find('[') else {
        return if key.is_empty() {
            Vec::new()
        } else {
            vec![Segment::Key(key.to_owned())]
        };
    };

    let head = &key[..first_bracket];
    if head.is_empty() {
        return Vec::new();
    }

    let mut segments = vec![Segment::Key(head.to_owned())];
    let mut rest = &key[first_bracket..];

    while let Some(after_open) = rest.strip_prefix('[') {
        if let Some(close) = after_open.find(']') {
            let inner = &after_open[..close];
            if inner.is_empty() {
                segments.push(Segment::Push);
            } else {
                segments.push(Segment::Key(inner.to_owned()));
            }
            rest = &after_open[close + 1..];
        } else {
            break;
        }
    }

    segments
}

fn insert_segments(map: &mut BTreeMap<String, QueryValue>, segments: &[Segment], value: String) {
    let Some((first, rest)) = segments.split_first() else {
        return;
    };

    let key = match first {
        Segment::Key(k) => k.clone(),
        Segment::Push => return,
    };

    if rest.is_empty() {
        map.insert(key, QueryValue::Scalar(value));
        return;
    }

    if let Some((next, rest_tail)) = rest.split_first() {
        match next {
            Segment::Push => {
                let entry = map.entry(key).or_insert_with(|| QueryValue::List(Vec::new()));
                if let QueryValue::List(list) = entry {
                    if rest_tail.is_empty() {
                        list.push(QueryValue::Scalar(value));
                    } else {
                        let mut child = BTreeMap::new();
                        insert_segments(&mut child, rest_tail, value);
                        list.push(QueryValue::Map(child));
                    }
                }
            }
            Segment::Key(_) => {
                let entry = map.entry(key).or_insert_with(|| QueryValue::Map(BTreeMap::new()));
                if let QueryValue::Map(child_map) = entry {
                    insert_segments(child_map, rest, value);
                } else {
                    let mut child_map = BTreeMap::new();
                    insert_segments(&mut child_map, rest, value);
                    *entry = QueryValue::Map(child_map);
                }
            }
        }
    }
}
