use std::io::{Read, stdin};
use std::path::{Path};
use std::fs::{read_to_string};
use yaml_rust::{YamlLoader, Yaml, ScanError};
use regex::{Regex};

type JVal = serde_json::Value;
type JMap<T> = serde_json::Map<String, T>;

pub type JsonMap = JMap<JVal>;

pub fn set_json_value(map: &mut JsonMap, key: &str, value: JVal)
{
    map.insert(String::from(key), value);
}

pub fn set_json_str_value(map: &mut JsonMap, key: &str, value: &str)
{
    set_json_value(map, key, JVal::String(String::from(value)));
}

pub fn set_json_bool_value(map: &mut JsonMap, key: &str, value: bool)
{
    set_json_value(map, key, JVal::Bool(value));
}

fn f64_to_json(v: f64) -> Option<JVal> {
    serde_json::Number::from_f64(v).map(JVal::Number)
}

fn i64_to_json(v: i64) -> Option<JVal> {
    f64_to_json(v as f64)
}

fn f64_str_to_json(v: &str) -> Option<JVal> {
    v.parse::<f64>().ok().and_then(f64_to_json)
}

// fn i64_str_to_json(v: &str) -> Option<JVal> {
//     v.parse::<i64>().ok().and_then(i64_to_json)
// }

// pub fn set_json_num_value(map: &mut JsonMap, key: &str, value: f64) {
//     set_json_value(map, key, match serde_json::Number::from_f64(value) {
//         Some(n) => JVal::Number(n),
//         None => JVal::Null,
//     });
// }

pub fn set_json_obj_value(map: &mut JsonMap, key: &str, value: JsonMap) {
    set_json_value(map, key, JVal::Object(value));
}

pub fn set_json_arr_value(map: &mut JsonMap, key: &str, value: Vec<JVal>) {
    set_json_value(map, key, JVal::Array(value));
}

pub fn set_json_str_arr_value<I>(map: &mut JsonMap, key: &str, value: I)
    where I: IntoIterator, I::Item: AsRef<str>
{
    set_json_arr_value(map, key,
        value.into_iter().map(|x| JVal::String(String::from(x.as_ref()))).collect());
}

const KEY_VALUE_PAIR_PATTERN: &str = r"^([a-zA-Z0-9_-]+)\s*=\s*(.+)$";

fn key_value_pair(s: &str) -> Option<(String, JVal)>
{
    let p = Regex::new(KEY_VALUE_PAIR_PATTERN).unwrap();
    match p.captures(s) {
        Some(caps) => Some((
            String::from(&caps[1]),
            value_to_json_value(&caps[2])
        )),
        None => None
    }
}

fn value_to_json_value(v: &str) -> JVal {
    // TODO recognize quotes around a string
    //      for bypassing null, bool, and number parsing
    let vlo: Option<String> = if v.len() <= 5 { Some(v.to_lowercase()) } else { None };
    let vc = vlo.as_deref().unwrap_or(v);
    match vc {
        "null" => JVal::Null,
        "true" | "on" | "yes" => JVal::Bool(true),
        "false" | "off" | "no" => JVal::Bool(false),
        _ => f64_str_to_json(v).unwrap_or(JVal::String(String::from(v)))
    }
}

pub fn parse_kvp_lines(s: &str) -> JsonMap {
    let mut result = JsonMap::new();
    for line in s.lines() {
        if line.len() == 0 || line.starts_with("#") { continue; }
        match key_value_pair(line) {
            Some((k, v)) => { result.insert(k, v); },
            None => { panic!("Failed to parse key-value-pair: {}", line); },
        }
    }
    result
}

const STDIN_INDICATOR: &str = "STDIN";

fn is_stdin_indicator(s: &str) -> bool {
    s.len() == STDIN_INDICATOR.len() && s.to_ascii_uppercase() == STDIN_INDICATOR
}

const MAX_FILEPATH_LENGTH: usize = 1023;

fn yaml_to_json(yaml: Yaml) -> Option<JsonMap> {
    fn y2j(y: Yaml) -> JVal {
        match y {
            Yaml::Null | Yaml::BadValue | Yaml::Alias(_) => JVal::Null,
            Yaml::Boolean(v) => JVal::Bool(v),
            Yaml::Real(v) => f64_str_to_json(&v).unwrap_or(JVal::Null),
            Yaml::Integer(v) => i64_to_json(v).unwrap_or(JVal::Null),
            Yaml::String(s) => JVal::String(s),
            Yaml::Array(xs) => JVal::Array(xs.into_iter().map(y2j).collect()),
            Yaml::Hash(h) => {
                let mut map = JsonMap::new();
                for (k, v) in h {
                    let ko = match k {
                        Yaml::String(s) => Some(s),
                        Yaml::Real(v) => Some(v),
                        Yaml::Integer(v) => Some(v.to_string()),
                        Yaml::Boolean(v) => Some(v.to_string()),
                        _ => None
                    };
                    if let Some(k_str) = ko {
                        map.insert(k_str, y2j(v));
                    }
                }
                JVal::Object(map)
            }
        }
    }

    let jv = y2j(yaml);
    if let JVal::Object(map) = jv { Some(map) } else { None }
}

fn yaml_docs_to_json(yaml_docs: Vec<Yaml>) -> impl Iterator<Item=JsonMap>
{
    yaml_docs.into_iter().filter_map(yaml_to_json)
}

pub fn parse_structure<F>(s: &str,
    allow_stdin: bool, stdin_consumed: &mut bool,
    parser: Option<F>)
    -> JsonMap
    where F: Fn(&str) -> JsonMap
{
    if s.len() == 0 { return JsonMap::new(); }

    let mut ext_input: Option<String> = None;
    if allow_stdin && !*stdin_consumed && is_stdin_indicator(s) {
        let mut stdin_str = String::new();
        match stdin().read_to_string(&mut stdin_str) {
            Err(err) => {
                eprintln!("{:?}", err);
                panic!("Failed to read from STDIN");
            },
            _ => {
                ext_input = Some(stdin_str);
                *stdin_consumed = true;
            }
        }
    } else if s.len() <= MAX_FILEPATH_LENGTH {
        let path = Path::new(s);
        if path.exists() {
            match read_to_string(path) {
                Ok(file_content) => {
                    ext_input = Some(file_content);
                },
                Err(err) => {
                    eprintln!("{:?}", err);
                    panic!("Failed to read file: {:?}", path);
                }
            };
        }
    }

    fn is_just_a_string(yaml_docs: &Vec<Yaml>) -> bool {
        yaml_docs.len() == 1 && matches!(yaml_docs[0], Yaml::String(_))
    }

    fn contains_bad_result(yaml_docs: &Vec<Yaml>) -> bool {
        yaml_docs.iter().any(|doc| matches!(doc, Yaml::BadValue))
    }

    let input = ext_input.as_deref().unwrap_or(s);

    let fallback_from_yaml = |err: Option<ScanError>| {
        if let Some(parser) = parser {
            return parser(input)
        } else if let Some(err) = err {
            eprintln!("{:?}", err);
        }
        panic!("Failed to parse YAML");
    };

    match YamlLoader::load_from_str(input) {
        Ok(yaml_data) if contains_bad_result(&yaml_data) => panic!("Invalid YAML"),
        Ok(yaml_data) if is_just_a_string(&yaml_data) => fallback_from_yaml(None),
        Ok(yaml_data) => merge_layers(yaml_docs_to_json(yaml_data)),
        Err(err) => fallback_from_yaml(Some(err)),
    }
}

pub fn merge_layers<T>(layers: T) -> JsonMap
    where T : IntoIterator<Item=JsonMap>
{
    let mut result = JsonMap::new();
    for layer in layers {
        for (k, v) in layer {
            result.insert(k, v);
        }
    }
    result
}

// pub fn pprint_json<T>(x: &T) -> String
//     where T: serde::Serialize
// {
//     serde_json::to_string_pretty(x).unwrap()
// }