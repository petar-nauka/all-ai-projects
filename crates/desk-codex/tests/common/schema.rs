//! As much of JSON Schema as the description of Codex uses. Stricter in one thing: a name
//! that the schema does not have is an error, because Codex would pass over it in silence.

use serde_json::{Map, Value, json};
use std::collections::BTreeSet;

pub struct Schema(pub Value);

/// The names that a schema has for an object. `None`: any name is allowed.
type Names = Option<BTreeSet<String>>;

impl Schema {
    fn at<'a>(&'a self, schema: &'a Value) -> &'a Value {
        match schema["$ref"].as_str() {
            Some(to) => self.at(self.0.pointer(&to[1..]).expect("a reference to nothing")),
            None => schema,
        }
    }

    pub fn definition(&self, name: &str) -> &Value {
        self.at(&self.0["definitions"][name])
    }

    /// The alternatives of the root, by the name of their method.
    pub fn methods(&self) -> Vec<(&str, &Value)> {
        let all = self.0["oneOf"].as_array().expect("no list of messages");
        all.iter().map(|m| (m["properties"]["method"]["enum"][0].as_str().unwrap(), m)).collect()
    }

    pub fn method(&self, name: &str) -> Option<&Value> {
        self.methods().into_iter().find(|(method, _)| *method == name).map(|(_, m)| m)
    }

    pub fn check(&self, value: &Value) -> Result<(), String> {
        self.whole(value, &self.0, "")
    }

    /// The value fits, and it has no name that the schema does not know.
    fn whole(&self, value: &Value, schema: &Value, at: &str) -> Result<(), String> {
        let names = self.fits(value, schema, at)?;
        if let (Some(names), Some(object)) = (names, value.as_object())
            && let Some(extra) = object.keys().find(|k| !names.contains(*k))
        {
            return Err(format!("{at}/{extra} is not in the description"));
        }
        Ok(())
    }

    fn fits(&self, value: &Value, schema: &Value, at: &str) -> Result<Names, String> {
        let schema = self.at(schema);
        if is_anything(schema) {
            return Ok(None);
        }
        let bad = |what: &Value| Err(format!("{at}: {value} is not {what}"));
        let types = match &schema["type"] {
            Value::Null => vec![],
            Value::Array(many) => many.iter().collect(),
            one => vec![one],
        };
        if !types.is_empty() && !types.iter().any(|t| is(value, t.as_str().unwrap())) {
            return bad(&schema["type"]);
        }
        if let Some(allowed) = schema["enum"].as_array()
            && !allowed.contains(value)
        {
            return bad(&schema["enum"]);
        }
        let mut names = Some(BTreeSet::new());
        if let Some(object) = value.as_object() {
            for name in schema["required"].as_array().into_iter().flatten() {
                let name = name.as_str().unwrap();
                if !object.contains_key(name) {
                    return Err(format!("{at}/{name} is missing"));
                }
            }
            for (name, inner) in schema["properties"].as_object().into_iter().flatten() {
                names.as_mut().unwrap().insert(name.clone());
                if let Some(value) = object.get(name) {
                    self.whole(value, inner, &format!("{at}/{name}"))?;
                }
            }
            match schema.get("additionalProperties") {
                Some(Value::Bool(true)) => names = None,
                Some(others @ Value::Object(_)) => {
                    let own = names.take().unwrap();
                    for (name, value) in object.iter().filter(|(n, _)| !own.contains(*n)) {
                        self.whole(value, others, &format!("{at}/{name}"))?;
                    }
                }
                _ => {}
            }
        }
        if let (Some(list), Some(inner)) = (value.as_array(), schema.get("items")) {
            for (i, value) in list.iter().enumerate() {
                self.whole(value, inner, &format!("{at}/{i}"))?;
            }
        }
        let mut join = |more: Names| match (&mut names, more) {
            (Some(names), Some(more)) => names.extend(more),
            _ => names = None,
        };
        for inner in schema["allOf"].as_array().into_iter().flatten() {
            join(self.fits(value, inner, at)?);
        }
        for one_of in ["oneOf", "anyOf"] {
            let Some(all) = schema[one_of].as_array() else { continue };
            let tried: Vec<_> = all.iter().map(|inner| self.fits(value, inner, at)).collect();
            // The longest complaint comes from the alternative that went deepest.
            let deepest = tried.iter().filter_map(|t| t.as_ref().err()).max_by_key(|e| {
                e.split([' ', ':']).next().map_or(0, |path| path.matches('/').count())
            });
            let complaint = deepest.cloned();
            let mut fitting = tried.into_iter().flatten().peekable();
            if fitting.peek().is_none() {
                return Err(complaint.unwrap_or_default());
            }
            fitting.for_each(&mut join);
        }
        Ok(names)
    }

    /// Values that fit: the fullest first, then one for every other choice in it, the
    /// emptiest last. A text says where it stands, so that two cannot be taken for each other.
    pub fn examples(&self, schema: &Value) -> Vec<Value> {
        self.some(schema, "", 7)
    }

    fn some(&self, schema: &Value, at: &str, depth: u8) -> Vec<Value> {
        let schema = self.at(schema);
        if is_anything(schema) {
            return vec![json!({ "any": at })];
        }
        if let Some(allowed) = schema["enum"].as_array() {
            return allowed.clone();
        }
        let alternatives = ["allOf", "oneOf", "anyOf"].iter().find_map(|k| schema[k].as_array());
        let own = schema["properties"].is_object();
        let Some(alternatives) = alternatives else {
            return self.plain(schema, at, depth);
        };
        if depth == 0
            && let Some(null) = alternatives.iter().find(|a| a["type"] == "null")
        {
            return self.plain(null, at, 0);
        }
        let mut all = vec![];
        for inner in alternatives {
            for mut value in self.some(inner, at, depth) {
                if let (true, Some(object)) = (own, value.as_object_mut()) {
                    let first = self.plain(schema, at, depth).swap_remove(0);
                    object.extend(first.as_object().unwrap().clone());
                }
                all.push(value);
            }
            // Deep inside one is enough, and some schemas contain themselves.
            if depth == 0 {
                break;
            }
        }
        // "Nothing" is not the fullest.
        all.sort_by_key(Value::is_null);
        all
    }

    fn plain(&self, schema: &Value, at: &str, depth: u8) -> Vec<Value> {
        let types: Vec<&str> = match &schema["type"] {
            Value::Array(many) => many.iter().filter_map(Value::as_str).collect(),
            one => one.as_str().into_iter().collect(),
        };
        let mut all = vec![];
        for one in types {
            match one {
                "null" => all.push(Value::Null),
                "boolean" => all.extend([true.into(), false.into()]),
                "integer" | "number" => all.push(7.into()),
                "string" => all.push(at.into()),
                "array" if depth == 0 => all.push(json!([])),
                "array" => {
                    let each = self.some(&schema["items"], &format!("{at}/0"), depth - 1);
                    all.push(each[..1].into());
                    all.extend(each[1..].iter().map(|one| json!([one])));
                    all.push(json!([]));
                }
                "object" => all.extend(self.objects(schema, at, depth)),
                other => panic!("{at}: the type {other} is new"),
            }
        }
        all
    }

    fn objects(&self, schema: &Value, at: &str, depth: u8) -> Vec<Value> {
        let required = |name: &str| {
            schema["required"].as_array().is_some_and(|all| all.iter().any(|r| r == name))
        };
        let (mut fullest, mut emptiest, mut others) = (Map::new(), Map::new(), vec![]);
        for (name, inner) in schema["properties"].as_object().into_iter().flatten() {
            if depth == 0 && !required(name) {
                continue;
            }
            let mut choices = self.some(inner, &format!("{at}/{name}"), depth.saturating_sub(1));
            let first = choices.remove(0);
            if required(name) {
                emptiest.insert(name.clone(), first.clone());
            }
            fullest.insert(name.clone(), first);
            others.extend(choices.into_iter().map(|choice| (name, choice)));
        }
        // An object whose names are free gets one of its own.
        let free = "a".to_string();
        if let Some(inner @ Value::Object(_)) = schema.get("additionalProperties")
            && depth > 0
        {
            let mut choices = self.some(inner, &format!("{at}/{free}"), depth - 1);
            fullest.insert(free.clone(), choices.remove(0));
            others.extend(choices.into_iter().map(|choice| (&free, choice)));
        }
        let mut all = vec![fullest.clone().into()];
        for (name, choice) in others {
            let mut other = fullest.clone();
            other.insert(name.clone(), choice);
            all.push(other.into());
        }
        all.push(emptiest.into());
        all
    }
}

/// A schema that asks for nothing: `true`, or only words about it.
fn is_anything(schema: &Value) -> bool {
    match schema {
        Value::Object(all) => {
            all.keys().all(|k| matches!(&**k, "description" | "default" | "title"))
        }
        other => other == true,
    }
}

fn is(value: &Value, kind: &str) -> bool {
    match kind {
        "null" => value.is_null(),
        "boolean" => value.is_boolean(),
        "integer" => value.is_i64() || value.is_u64(),
        "number" => value.is_number(),
        "string" => value.is_string(),
        "array" => value.is_array(),
        "object" => value.is_object(),
        other => panic!("the type {other} is new"),
    }
}
