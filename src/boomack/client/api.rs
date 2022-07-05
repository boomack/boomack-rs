use std::time::Duration;
use std::collections::HashMap;
use std::error::Error;
use std::path::PathBuf;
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
    // GET,
    POST,
    // PUT,
    // DELETE,
}

pub type ClientRequestHeaders = HashMap<String, String>;

pub enum ClientRequestBody {
    None,
    Json(JsonMap),
    FileContent(PathBuf),
    StdIn,
}

pub struct ClientRequest {
    pub method: ClientRequestMethod,
    pub route: String,
    pub headers: ClientRequestHeaders,
    pub body: ClientRequestBody,
}

impl ClientRequest {

    pub fn new(method: ClientRequestMethod, route: String) -> ClientRequest {
        ClientRequest {
            method: method,
            route: route,
            headers: HashMap::new(),
            body: ClientRequestBody::None,
        }
    }

    pub fn set_header<K, V>(&mut self, name: K, value: V)
        where K : Into<String>, V : Into<String>
    {
        self.headers.insert(name.into(), value.into());
    }

    pub fn set_json_body(&mut self, data: JsonMap) {
        self.body = ClientRequestBody::Json(data);
    }

    pub fn set_file_body(&mut self, filename: PathBuf) {
        self.body = ClientRequestBody::FileContent(filename);
    }

    pub fn set_stdin_body(&mut self) {
        self.body = ClientRequestBody::StdIn;
    }

    // pub fn get(route: String) -> ClientRequest { Self::new(ClientRequestMethod::GET, route) }
    pub fn post(route: String) -> ClientRequest { Self::new(ClientRequestMethod::POST, route) }
    // pub fn put(route: String) -> ClientRequest { Self::new(ClientRequestMethod::PUT, route) }
    // pub fn delete(route: String) -> ClientRequest { Self::new(ClientRequestMethod::DELETE, route) }

}

pub fn run_request(cfg: &Config, mut client_request: ClientRequest) {
    client_request.set_header("Accept", cfg.client.get_format());

    if cfg.is_dry_run() {
        if cfg.use_curl_syntax() {
            display_request_curl(cfg, client_request)
        } else {
            display_request_plain(cfg, client_request)
        }
        return
    }
    let request_url = build_request_url(cfg, &client_request.route);
    for attempt in 1..=cfg.client.get_retry() + 1 {
        let agent = init_agent(cfg);
        let mut req = match client_request.method {
            // ClientRequestMethod::GET => agent.get(&request_url),
            ClientRequestMethod::POST => agent.post(&request_url),
            // ClientRequestMethod::PUT => agent.put(&request_url),
            // ClientRequestMethod::DELETE => agent.delete(&request_url),
        };
        for (name, value) in &client_request.headers {
            req = req.set(name, value);
        }
        let res = match &client_request.body {
            ClientRequestBody::None => req.call(),
            ClientRequestBody::Json(data) => req.send_json(data),
            ClientRequestBody::FileContent(filename) => {
                let file_in = File::open(filename).expect("Could not open input file");
                req.send(file_in)
            },
            ClientRequestBody::StdIn => req.send(stdin()),
        };
        match res {
            Ok(res) => {
                println!("{}", res.into_string().unwrap_or(String::from("<BINARY RESPONSE CONTENT>")));
                break;
            },
            Err(err) => {
                if cfg.client.get_retry() > 0 {
                    eprintln!("Attempt {} failed", attempt);
                }
                match err {
                    ureq::Error::Status(code, res) => {
                        eprintln!("HTTP Status {}", code);
                        eprintln!();
                        println!("{}", res.into_string().unwrap_or(String::from("<BINARY RESPONSE CONTENT>")));
                    },
                    ureq::Error::Transport(err) => {
                        eprintln!("{}", err.message().unwrap());
                        if let Some(source) = err.source() {
                            eprintln!("{}", source);
                        }
                    },
                }
                if attempt < cfg.client.get_retry() + 1 { println!("...Retry..."); }
            }
        };
    }
}

pub fn display_request_plain(cfg: &Config, client_request: ClientRequest) {
    let request_url = build_request_url(cfg, &client_request.route);

    println!("TODO: Print Request Plain");
    println!("{}", request_url);
}

pub fn display_request_curl(cfg: &Config, client_request: ClientRequest) {
    let request_url = build_request_url(cfg, &client_request.route);

    println!("TODO: Print Request cURL");
    println!("{}", request_url);
}