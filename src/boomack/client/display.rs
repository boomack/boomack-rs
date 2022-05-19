use std::path::Path;
use http_types::mime::Mime;
use http_types::headers::{HeaderValues, ToHeaderValues};
use super::cli::CommandLineArgs;
use super::api::*;

fn init_display_request_body(args: &CommandLineArgs) -> JsonMap {
    let mut req = JsonMap::new();
    let (panel, slot) = parse_location(args.location.as_deref());
    if let Some(panel_id) = panel {
        set_json_value(&mut req, "panel", panel_id);
    }
    if let Some(slot_id) = slot {
        set_json_value(&mut req, "slot", slot_id);
    }
    if let Some(content_type) = args.content_type.as_deref() {
        set_json_value(&mut req, "type", content_type);
    }
    req
}

pub fn display_text(args: &CommandLineArgs, text: &str) -> Option<String> {
    let request_url = build_request_url(&args, "display");
    let mut body = init_display_request_body(&args);
    set_json_value(&mut body, "text", text);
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

fn build_stream_display_request_route(args: &CommandLineArgs) -> String {
    let (panel, slot) = parse_location(args.location.as_deref());
    let mut route = String::from("panels/");
    route.push_str(panel.unwrap_or("default"));
    if let Some(slot_id) = slot {
        route.push_str("/slots/");
        route.push_str(slot_id);
    }
    route.push_str("/display");
    route
}

fn derive_content_type(given_type: Option<&str>, filename: &str) -> String {
    if given_type.is_some() {
        return String::from(given_type.unwrap());
    }
    let file_ext = Path::new(filename).extension();
    let guessed_type = file_ext
        .map(|ext| Mime::from_extension(ext.to_string_lossy().into_owned()))
        .unwrap_or(None)
        .map(|mime| String::from(HeaderValues::from_iter(mime.to_header_values().unwrap()).as_str()));
    guessed_type.unwrap_or(String::from("application/octet-stream"))
}

pub fn display_file(args: &CommandLineArgs, filename: &str) -> Option<String> {
    let route = build_stream_display_request_route(&args);
    let request_url = build_request_url(&args, &route);
    let agent = init_agent();
    let content_type = derive_content_type(args.content_type.as_deref(), filename);
    let req = agent.post(&request_url)
        .set("Content-Type", &content_type);
    let file_in = std::fs::File::open(Path::new(filename)).expect("Input file not found");
    match req.send(file_in) {
        Ok(res) => res.into_string().ok(),
        Err(error) => {
            println!("Error: {}", error);
            None
        }
    }
}