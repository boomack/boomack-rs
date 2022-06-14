use std::path::Path;
use std::io::{Read, stdin};
use std::fs::File;
use http_types::mime::Mime;
use http_types::headers::{HeaderValues, ToHeaderValues};
use super::cli::{CommandLineArgs, DisplayCommand};
use super::structs::*;
use super::api::*;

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

fn init_display_request_body(cmd: &DisplayCommand, mut options: JsonMap) -> JsonMap {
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
    }
    req
}

fn display_json_request(args: &CommandLineArgs, body: JsonMap) -> Option<String> {
    let request_url = build_request_url(args, "display");
    let agent = init_agent();
    match agent.post(&request_url).send_json(body)
    {
        Ok(res) => res.into_string().ok(),
        Err(error) => {
            println!("Error: {}", error);
            None
        }
    }
}

pub fn display_text(
    args: &CommandLineArgs, cmd: &DisplayCommand,
    options: JsonMap, text: &str)
    -> Option<String>
{
    let mut body = init_display_request_body(cmd, options);
    set_json_str_value(&mut body, "text", text);
    display_json_request(args, body)
}

pub fn display_url(
    args: &CommandLineArgs, cmd: &DisplayCommand,
    options: JsonMap, url: &str)
    -> Option<String>
{
    let mut body = init_display_request_body(cmd, options);
    set_json_str_value(&mut body, "src", url);
    display_json_request(args, body)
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

fn derive_content_type(filename: &str) -> Option<String> {
    let file_ext = Path::new(filename).extension();
    let guessed_type = file_ext
        .map(|ext| Mime::from_extension(ext.to_string_lossy().into_owned()))
        .unwrap_or(None)
        .map(|mime| String::from(HeaderValues::from_iter(mime.to_header_values().unwrap()).as_str()));
    guessed_type
}

fn display_stream<T: Read + Sized>(
    args: &CommandLineArgs, cmd: &DisplayCommand,
    options: JsonMap, stream: T, content_type: Option<&str>)
    -> Option<String>
{
    let route = build_stream_display_request_route(cmd);
    let request_url = build_request_url(args, &route);
    let agent = init_agent();
    let mut req = agent.post(&request_url);
    req = req.set("Content-Type", content_type.unwrap_or("application/octet-stream"));
    if !options.is_empty() {
        let json_options = serde_json::to_string(&options).unwrap();
        let b64_options = base64::encode(json_options);
        req = req.set("X-Boomack-Options", &b64_options);
    }
    match req.send(stream) {
        Ok(res) => res.into_string().ok(),
        Err(error) => {
            println!("Error: {}", error);
            None
        }
    }
}

pub fn display_file(
    args: &CommandLineArgs, cmd: &DisplayCommand,
    options: JsonMap, filename: &str)
    -> Option<String>
{
    let given_content_type = cmd.content_type.as_deref();
    let derived_content_type = derive_content_type(filename);
    let content_type = given_content_type.or(derived_content_type.as_deref());
    let file_in = File::open(Path::new(filename)).expect("Input file not found");
    display_stream(args, cmd, options, file_in, content_type)
}

pub fn display_stdin(
    args: &CommandLineArgs, cmd: &DisplayCommand,
    options: JsonMap)
    -> Option<String>
{
    let std_in = stdin();
    display_stream(args, cmd, options, std_in, cmd.content_type.as_deref())
}
