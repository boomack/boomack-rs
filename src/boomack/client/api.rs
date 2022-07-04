use std::time::Duration;
use std::collections::HashMap;
use std::path::Path;
use std::fs::File;
use std::io::{stdin};
use ureq::{Agent, AgentBuilder};
use super::config::Config;
use super::structs::JsonMap;

pub fn build_request_url(cfg: &Config, route: &str) -> String {
    let mut url = cfg.server.get_api_url();
    if !url.ends_with('/') { url.push('/'); }
    url.push_str("v1/");
    url.push_str(if route.starts_with('/') { &route[1..] } else { route });
    url
}

pub fn init_agent(cfg: &Config) -> Agent {
    AgentBuilder::new()
        .timeout(Duration::from_secs_f32(cfg.client.get_timeout()))
        .build()
}

pub fn parse_location(location: Option<&str>) -> (Option<&str>, Option<&str>) {
    match location {
        Some(location) if location.contains('/') => {
            let s = location.find('/').unwrap();
            let panel_id = &location[..s];
            let slot_id = &location[s+1..];
            (if panel_id.is_empty() { None } else { Some(panel_id) },
             if slot_id.is_empty() { None } else { Some(slot_id) })
        },
        Some(slot) => { (None, Some(slot)) },
        None => { (None, None) },
    }
}

pub enum ClientRequestMethod {
    GET,
    POST,
    PUT,
    DELETE,
}

pub type ClientRequestHeaders = HashMap<String, String>;

pub enum ClientRequestBody<'t> {
    Text(String),
    Json(JsonMap),
    FileContent(&'t Path),
    StdIn,
}

pub struct ClientRequest<'t> {
    pub method: ClientRequestMethod,
    pub route: String,
    pub headers: ClientRequestHeaders,
    pub body: ClientRequestBody<'t>,
}

pub fn run_request(cfg: &Config, client_request: ClientRequest) {
    if cfg.is_dry_run() {
        if cfg.use_curl_syntax() {
            display_request_curl(cfg, client_request)
        } else {
            display_request_plain(cfg, client_request)
        }
        return
    }
    let request_url = build_request_url(cfg, &client_request.route);
    let agent = init_agent(cfg);
    let mut req = match client_request.method {
        ClientRequestMethod::GET => agent.get(&request_url),
        ClientRequestMethod::POST => agent.post(&request_url),
        ClientRequestMethod::PUT => agent.put(&request_url),
        ClientRequestMethod::DELETE => agent.delete(&request_url),
    };
    for (name, value) in client_request.headers {
        req = req.set(&name, &value);
    }
    let res = match client_request.body {
        ClientRequestBody::Text(txt) => req.send_string(&txt),
        ClientRequestBody::Json(data) => req.send_json(data),
        ClientRequestBody::FileContent(filename) => {
            let file_in = File::open(Path::new(filename)).expect("Input file not found");
            req.send(file_in)
        },
        ClientRequestBody::StdIn => req.send(stdin()),
    };
    match res {
        Ok(res) => {
            match cfg.client.get_format() {
                _ => {
                    // TODO print result in format
                    println!("TODO: print response");
                }
            }
        },
        Err(err) => {
            println!("Error: {:?}", err);
        }
    };
}

pub fn display_request_plain(cfg: &Config, req: ClientRequest) {
    println!("Print Request Plain")
}

pub fn display_request_curl(cfg: &Config, req: ClientRequest) {
    println!("Print Request cURL")
}