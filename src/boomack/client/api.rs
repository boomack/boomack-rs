use std::time::Duration;
use std::collections::HashMap;
use std::error::Error;
use std::path::PathBuf;
use std::fs::File;
use std::io::stdin;
use http_types::Url;
use ureq::{Agent, AgentBuilder};
use sysinfo::{SystemExt, ProcessExt};
use std::io::Write;
use termcolor::{Buffer, BufferWriter, WriteColor, ColorSpec, Color};
use super::config::{Config, trace};
use super::structs::{JsonMap, pprint_json};

pub fn build_request_url(cfg: &Config, route: &str) -> String {
    let mut url = cfg.server.get_api_url();
    if !url.ends_with('/') { url.push('/'); }
    url.push_str("v1/");
    url.push_str(if route.starts_with('/') { &route[1..] } else { route });
    url
}

pub fn init_agent(cfg: &Config) -> Agent {
    AgentBuilder::new()
        .timeout_connect(Duration::from_secs_f32(cfg.client.get_timeout()))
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
            display_request_curl(cfg, client_request).unwrap();
        } else {
            display_request_plain(cfg, client_request).unwrap();
        }
        return
    }

    client_request.set_header("User-Agent", format!("boomack-client-rs/{}", env!("CARGO_PKG_VERSION")));

    let request_url = build_request_url(cfg, &client_request.route);
    for attempt in 1..=cfg.client.get_retry() + 1 {
        trace(cfg, &format!("Attempt {}", attempt));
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
        trace(cfg, &format!("Sending request to {}", request_url));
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
                trace(cfg, &format!("Received HTTP response [{}] {}", res.status(), res.status_text()));
                print!("{}", res.into_string().unwrap_or(String::from("<BINARY RESPONSE CONTENT>")));
                break;
            },
            Err(err) => {
                if cfg.client.get_retry() > 0 {
                    eprintln!("Attempt {} failed", attempt);
                }
                match err {
                    ureq::Error::Status(code, res) => {
                        trace(cfg, &format!("Received HTTP response [{}] {}", res.status(), res.status_text()));
                        eprintln!("HTTP Status {}", code);
                        eprintln!();
                        print!("{}", res.into_string().unwrap_or(String::from("<BINARY RESPONSE CONTENT>")));
                    },
                    ureq::Error::Transport(err) => {
                        trace(cfg, "Network error");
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

fn request_method_name(client_request: &ClientRequest) -> &str {
    match client_request.method {
        // ClientRequestMethod::GET => "GET",
        ClientRequestMethod::POST => "POST",
        // ClientRequestMethod::PUT => "PUT",
        // ClientRequestMethod::DELETE => "DELETE",
    }
}

type IoResult = Result<(), std::io::Error>;

fn reset_color(buf: &mut Buffer) -> IoResult {
    buf.set_color(ColorSpec::new().set_reset(true))?;
    IoResult::Ok(())
}

fn set_color(buf: &mut Buffer, color: Color, intense: bool, dimmed: bool) -> IoResult {
    buf.set_color(ColorSpec::new()
        .set_fg(Some(color))
        .set_intense(intense)
        .set_dimmed(dimmed))?;
    IoResult::Ok(())
}

pub fn display_request_plain(cfg: &Config, client_request: ClientRequest) -> IoResult {
    let method = request_method_name(&client_request);
    let host_url_str = cfg.server.get_api_url();
    let host_url = Url::parse(&host_url_str).unwrap();

    let bw = BufferWriter::stdout(cfg.color_choice());
    let mut buf = bw.buffer();

    // set_color(&mut buf, Color::White, false, true)?;
    // write!(&mut buf, "Server")?;
    // set_color(&mut buf, Color::White, false, false)?;
    // write!(&mut buf, ": ")?;
    // set_color(&mut buf, Color::Cyan, true, false)?;
    // writeln!(&mut buf, "{}", host_url_str)?;
    // reset_color(&mut buf)?;
    // writeln!(&mut buf, "")?;
    set_color(&mut buf, Color::Blue, true, false)?;
    write!(&mut buf, "{} ", method)?;
    set_color(&mut buf, Color::Cyan, true, false)?;
    write!(&mut buf, "/v1/{} ", client_request.route)?;
    set_color(&mut buf, Color::White, false, false)?;
    write!(&mut buf, "HTTP/1.1")?;
    buf.set_color(ColorSpec::new().set_reset(true))?;
    writeln!(&mut buf, "")?;

    fn write_header(buf: &mut Buffer, name: &str, value: &str, color: Color, intense: bool) -> IoResult {
        set_color(buf, Color::White, false, false)?;
        write!(buf, "{}: ", name)?;
        set_color(buf, color, intense, false)?;
        write!(buf, "{}", value)?;
        reset_color(buf)?;
        writeln!(buf, "")?;
        IoResult::Ok(())
    }

    write_header(&mut buf, "Host", &format!("{}:{}",
        host_url.host_str().unwrap(),
        host_url.port_or_known_default().unwrap()),
        Color::Cyan, true)?;
    for (name, value) in &client_request.headers {
        write_header(&mut buf, name, value, Color::Yellow, true)?;
    }
    if matches!(client_request.body, ClientRequestBody::Json(_)) {
        write_header(&mut buf, "Content-Type", "application/json", Color::Yellow, true)?;
    }
    match client_request.body {
        ClientRequestBody::None => {},
        ClientRequestBody::Json(data) => {
            writeln!(&mut buf, "")?;
            buf.set_color(ColorSpec::new().set_fg(Some(Color::Green)).set_intense(true))?;
            write!(&mut buf, "{}", pprint_json(&data))?;
            buf.set_color(ColorSpec::new().set_reset(true))?;
            writeln!(&mut buf, "")?;
        },
        ClientRequestBody::FileContent(path) => {
            writeln!(&mut buf, "")?;
            buf.set_color(ColorSpec::new().set_fg(Some(Color::Green)))?;
            write!(&mut buf, "<FILE CONTENT: {}>", path.to_string_lossy())?;
            buf.set_color(ColorSpec::new().set_reset(true))?;
            writeln!(&mut buf, "")?;
        },
        ClientRequestBody::StdIn => {
            writeln!(&mut buf, "")?;
            buf.set_color(ColorSpec::new().set_fg(Some(Color::Green)))?;
            write!(&mut buf, "<STDIN>")?;
            buf.set_color(ColorSpec::new().set_reset(true))?;
            writeln!(&mut buf, "")?;
        }
    }
    bw.print(&buf)?;
    IoResult::Ok(())
}

fn parent_exe() -> Option<String> {
    if let Ok(pid) = sysinfo::get_current_pid() {
        let mut sys = sysinfo::System::new();
        sys.refresh_process(pid);
        if let Some(proc) = sys.process(pid) {
            if let Some(parent_pid) = proc.parent() {
                sys.refresh_process(parent_pid);
                if let Some(parent_proc) = sys.process(parent_pid) {
                    return Some(String::from(parent_proc.exe().to_string_lossy()));
                }
            }
        }
    }
    return None;
}

fn is_in_cmd(parent: &str) -> bool {
    if parent.ends_with("cmd.exe") {
        return true;
    }
    return false;
}

fn is_in_powershell(parent: &str) -> bool {
    if parent.ends_with("powershell.exe") ||
        parent.ends_with("pwsh.exe") ||
        parent.ends_with("pwsh") {
        return true;
    }
    return false;
}

enum ParentShell {
    Unknown,
    PowerShell,
    Cmd,
}

fn get_parent_shell() -> ParentShell {
    if let Some(process_parent) = parent_exe() {
        if is_in_cmd(&process_parent) {
            return ParentShell::Cmd;
        }
        if is_in_powershell(&process_parent) {
            return ParentShell::PowerShell;
        }
    }
    return ParentShell::Unknown;
}

pub fn display_request_curl(cfg: &Config, client_request: ClientRequest) -> IoResult {
    let bw = BufferWriter::stdout(cfg.color_choice());
    let mut buf = bw.buffer();

    fn flag(buf: &mut Buffer, name: &str, value: &str, color: Color, intense: bool) -> IoResult {
        set_color(buf, Color::White, false, false)?;
        write!(buf, " {}", name)?;
        set_color(buf, color, intense, false)?;
        write!(buf, " {}", value)?;
        reset_color(buf)?;
        Ok(())
    }

    reset_color(&mut buf)?;
    set_color(&mut buf, Color::White, true, false)?;
    write!(&mut buf, "curl")?;

    // if !matches!(&client_request.method, ClientRequestMethod::GET) {
        let method = request_method_name(&client_request);
        flag(&mut buf, "-X", method, Color::Blue, true)?;
    // }
    if let Some(timeout) = cfg.client.timeout {
        flag(&mut buf, "--connect-timeout", &timeout.to_string(), Color::White, false)?;
    }
    for (name, value) in &client_request.headers {
        flag(&mut buf, "-H", &format!("\"{}: {}\"", name, value), Color::Yellow, true)?;
    }
    match client_request.body {
        ClientRequestBody::None => {},
        ClientRequestBody::Json(data) => {
            flag(&mut buf, "-H", "\"Content-Type: application/json\"", Color::Yellow, true)?;
            let mut json = serde_json::to_string(&data).unwrap();
            match get_parent_shell() {
                ParentShell::Cmd => {
                    json = json.replace("\\\"", "\\\\\"");
                    json = json.replace('"', "\"\"");
                },
                ParentShell::PowerShell => {
                    json = json.replace('`', "``");
                    json = json.replace('"', "\\`\"");
                },
                _ => {
                    json = json.replace('\\', "\\\\");
                    json = json.replace('"', "\\\"");
                },
            }
            flag(&mut buf, "-d", &format!("\"{}\"", json), Color::Green, true)?;
        },
        ClientRequestBody::FileContent(path) => {
            flag(&mut buf, " --data-binary", &format!(" \"@{}\"", path.to_string_lossy()), Color::Green, false)?;
        },
        ClientRequestBody::StdIn => {
            flag(&mut buf, " --data-binary", " @-", Color::Green, false)?;
        },
    }
    let request_url = build_request_url(cfg, &client_request.route);
    set_color(&mut buf, Color::Cyan, true, false)?;
    write!(&mut buf, " {}", request_url)?;
    reset_color(&mut buf)?;

    bw.print(&buf)?;
    IoResult::Ok(())
}