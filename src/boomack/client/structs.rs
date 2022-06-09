use std::io::{Read, stdin};
use std::path::{Path};
use std::fs::{read_to_string};
use yaml_rust::{YamlLoader, Yaml};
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

// pub fn set_json_bool_value(map: &mut JsonMap, key: &str, value: bool)
// {
//     set_json_value(map, key, JVal::Bool(value));
// }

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

// pub fn set_json_arr_value(map: &mut JsonMap, key: &str, value: Vec<JVal>) {
//     set_json_value(map, key, JVal::Array(value));
// }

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

const NEW_LINE: &str = "\r\n|\r|\n";

pub fn parse_kvp_lines(s: &str) -> JsonMap {
    let mut result = JsonMap::new();
    let nl = Regex::new(NEW_LINE).unwrap();
    println!("KVP: {:?}", s);
    for line in nl.split(s) {
        println!("LINE: {:?}", line);
        match key_value_pair(line) {
            Some((k, v)) => { result.insert(k, v); },
            None => { },
        }
    }
    result
}

const STDIN_INDICATOR: &str = "STDIN";

fn is_stdin_indicator(s: &str) -> bool {
    s.len() == STDIN_INDICATOR.len() && s.to_ascii_uppercase() == STDIN_INDICATOR
}

const MAX_FILEPATH_LENGTH: usize = 1023;

fn yaml_to_json(yaml: Vec<Yaml>) -> JsonMap {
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

    let mut results: Vec<JsonMap> = Vec::new();
    for doc in yaml {
        let jv = y2j(doc);
        if let JVal::Object(map) = jv {
            results.push(map);
        }
    }
    merge_layers(results.into_iter())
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
                print!("{:?}", err);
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
                    print!("{:?}", err);
                    panic!("Failed to read file: {:?}", path);
                }
            };
        }
    }
    let input = ext_input.as_deref().unwrap_or(s);
    match YamlLoader::load_from_str(input) {
        // TODO recognize bad values in yaml result as parse error
        Ok(yaml_data) => yaml_to_json(yaml_data),
        Err(err) => {
            if let Some(parser) = parser {
                parser(input)
            } else {
                print!("{:?}", err);
                panic!("Failed to parse YAML");
            }
        }
    }
}

pub fn merge_layers<T>(layers: T) -> JsonMap
    where T : Iterator<Item=JsonMap>
{
    let mut result = JsonMap::new();
    for layer in layers {
        println!("LAYER: {:?}", layer);
        for (k, v) in layer {
            result.insert(k, v);
        }
    }
    result
}
