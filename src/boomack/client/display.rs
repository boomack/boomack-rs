use std::path::PathBuf;
use std::path::Path;
use http_types::url::Url;
use http_types::mime::Mime;
use http_types::headers::{HeaderValues, ToHeaderValues};
use super::cli::{DisplayCommand};
use super::config::{Config, trace};
use super::structs::*;
use super::api::*;

fn mime_from_extension(ext: &str) -> Option<Mime> {
    let ext_low = ext.to_lowercase();
    match ext_low.as_ref() {
        // text types
        "txt" => Some(Mime::from("text/plain")),
        "htm" | "html" => Some(Mime::from("text/html")),

        // data types
        "xml" | "xsd" | "xslt" => Some(Mime::from("text/xml")),
        "json" => Some(Mime::from("application/json")),
        "yaml" | "yml" => Some(Mime::from("application/yaml")),

        // programming languages
        "css" => Some(Mime::from("text/css")),
        "js" | "jsm" => Some(Mime::from("application/javascript")),
        "ts" => Some(Mime::from("application/typescript")),

        // image types
        "png" => Some(Mime::from("image/png")),
        "jpg" | "jpeg" => Some(Mime::from("image/jpeg")),
        "gif" => Some(Mime::from("image/gif")),
        _ => None
    }
}

fn init_predefined_options(cmd: &DisplayCommand, options: &mut JsonMap) {
    if let Some(cache) = &cmd.cache {
        set_json_str_value(options, "cache", cache);
    }
    if cmd.embed {
        set_json_bool_value(options, "embed", true);
    }
    if let Some(extend) = &cmd.extend {
        set_json_str_value(options, "extend", extend);
    } else if cmd.append {
        set_json_str_value(options, "extend", "end");
    } else if cmd.prepend {
        set_json_str_value(options, "extend", "start");
    }
    if cmd.debug {
        set_json_bool_value(options, "debug", true);
    }
}

fn init_display_request_body(
    cmd: &DisplayCommand, mut options: JsonMap,
    default_content_type: Option<&str>) -> JsonMap
{
    let mut req = JsonMap::new();
    let (panel, slot) = parse_location(cmd.location.as_deref());
    if !cmd.presets.is_empty() {
        set_json_str_arr_value(&mut req, "presets", &cmd.presets);
    }
    init_predefined_options(cmd, &mut options);
    if !options.is_empty() {
        set_json_obj_value(&mut req, "options", options);
    }
    if let Some(panel_id) = panel {
        set_json_str_value(&mut req, "panel", panel_id);
    }
    if let Some(slot_id) = slot {
        set_json_str_value(&mut req, "slot", slot_id);
    }
    if let Some(content_type) = cmd.content_type.as_deref() {
        set_json_str_value(&mut req, "type", content_type);
    } else if let Some(content_type) = default_content_type {
        set_json_str_value(&mut req, "type", content_type);
    }
    req
}

fn display_json_request(cfg: &Config, body: JsonMap) {
    let mut req = ClientRequest::post(String::from("display"));
    req.set_json_body(body);
    run_request(cfg, req)
}

pub fn display_text(
    cfg: &Config, cmd: &DisplayCommand,
    options: JsonMap, text: &str)
{
    let mut body = init_display_request_body(cmd, options, Some("application/text"));
    set_json_str_value(&mut body, "text", text);
    display_json_request(cfg, body)
}

fn derive_content_type_from_url(url: &str) -> Option<String> {
    Url::parse(url).ok().and_then(|url| {
        url.path().split('.').last()
            .and_then(|path_ext| mime_from_extension(path_ext))
            .map(|mime| String::from(HeaderValues::from_iter(mime.to_header_values().unwrap()).as_str()))
    })
}

pub fn display_url(
    cfg: &Config, cmd: &DisplayCommand,
    options: JsonMap, url: &str)
{
    let derived_content_type: Option<String>;
    let default_content_type = if matches!(cmd.content_type, Some(_)) {
        None
    } else {
        derived_content_type = derive_content_type_from_url(url);
        if let Some(mime) = &derived_content_type {
            trace(&cfg, &format!("MIME type from file extension in URL path: {}", mime));
        }
        derived_content_type.as_deref()
    };
    let mut body = init_display_request_body(cmd, options,
        default_content_type.as_deref());

    set_json_str_value(&mut body, "src", url);
    display_json_request(cfg, body)
}

fn build_stream_display_request_route(cmd: &DisplayCommand) -> String {
    let (panel, slot) = parse_location(cmd.location.as_deref());
    let mut route = String::from("panels/");
    route.push_str(panel.unwrap_or("default"));
    if let Some(slot_id) = slot {
        route.push_str("/slots/");
        route.push_str(slot_id);
    }
    route.push_str("/display");
    route
}

fn derive_content_type_from_filename(filename: &str) -> Option<String> {
    Path::new(filename).extension()
        .and_then(|file_ext| mime_from_extension(&file_ext.to_string_lossy()))
        .map(|mime| String::from(HeaderValues::from_iter(mime.to_header_values().unwrap()).as_str()))
}

fn build_stream_display_request(
    cmd: &DisplayCommand,
    options: JsonMap, content_type: Option<&str>)
    -> ClientRequest
{
    let route = build_stream_display_request_route(cmd);
    let mut req = ClientRequest::post(route);
    req.set_header("Content-Type", content_type.unwrap_or("application/octet-stream"));
    if !options.is_empty() {
        let json_options = serde_json::to_string(&options).unwrap();
        let b64_options = base64::encode(json_options);
        req.set_header("X-Boomack-Options", b64_options);
    }
    req
}

pub fn display_file(
    cfg: &Config, cmd: &DisplayCommand,
    options: JsonMap, filename: &str)
{
    let derived_content_type: Option<String>;
    let default_content_type = if matches!(cmd.content_type, Some(_)) {
        None
    } else {
        derived_content_type = derive_content_type_from_filename(filename);
        if let Some(mime) = &derived_content_type {
            trace(&cfg, &format!("MIME type from file extension: {}", mime));
        }
        derived_content_type.as_deref()
    };
    let mut req = build_stream_display_request(cmd, options, default_content_type);
    req.set_file_body(PathBuf::from(filename));
    run_request(cfg, req);
}

pub fn display_stdin(
    cfg: &Config, cmd: &DisplayCommand,
    options: JsonMap)
{
    let mut req = build_stream_display_request(cmd, options, cmd.content_type.as_deref());
    req.set_stdin_body();
    run_request(cfg, req);
}
