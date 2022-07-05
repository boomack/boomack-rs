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
use atty;
use termcolor::{ColorChoice, Buffer, BufferWriter, WriteColor, ColorSpec, Color};
use super::config::Config;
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
    client_request.set_header("User-Agent", format!("boomack-client-rs/{}", env!("CARGO_PKG_VERSION")));

    if cfg.is_dry_run() {
        if cfg.use_curl_syntax() {
            display_request_curl(cfg, client_request)
        } else {
            display_request_plain(cfg, client_request).unwrap();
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
                print!("{}", res.into_string().unwrap_or(String::from("<BINARY RESPONSE CONTENT>")));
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
                        print!("{}", res.into_string().unwrap_or(String::from("<BINARY RESPONSE CONTENT>")));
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

fn request_method_name(client_request: &ClientRequest) -> &str {
    match client_request.method {
        // ClientRequestMethod::GET => "GET",
        ClientRequestMethod::POST => "POST",
        // ClientRequestMethod::PUT => "PUT",
        // ClientRequestMethod::DELETE => "DELETE",
    }
}

fn color_choice(cfg: &Config) -> ColorChoice {
    if cfg.allow_color() && atty::is(atty::Stream::Stdout) {
        ColorChoice::Auto
    } else {
        ColorChoice::Never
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

    let bw = BufferWriter::stdout(color_choice(cfg));
    let mut buf = bw.buffer();

    set_color(&mut buf, Color::White, false, true)?;
    write!(&mut buf, "Server")?;
    set_color(&mut buf, Color::White, false, false)?;
    write!(&mut buf, ": ")?;
    set_color(&mut buf, Color::White, true, false)?;
    writeln!(&mut buf, "{}", host_url_str)?;
    reset_color(&mut buf)?;
    writeln!(&mut buf, "")?;
    set_color(&mut buf, Color::Blue, true, false)?;
    write!(&mut buf, "{} ", method)?;
    set_color(&mut buf, Color::Cyan, true, false)?;
    write!(&mut buf, "/{} ", client_request.route)?;
    set_color(&mut buf, Color::White, false, true)?;
    write!(&mut buf, "HTTP/1.1")?;
    buf.set_color(ColorSpec::new().set_reset(true))?;
    writeln!(&mut buf, "")?;

    fn write_header(buf: &mut Buffer, name: &str, value: &str) -> IoResult {
        set_color(buf, Color::White, false, true)?;
        write!(buf, "{}", name)?;
        set_color(buf, Color::White, false, false)?;
        write!(buf, ": ")?;
        set_color(buf, Color::Yellow, true, false)?;
        write!(buf, "{}", value)?;
        reset_color(buf)?;
        writeln!(buf, "")?;
        IoResult::Ok(())
    }

    write_header(&mut buf, "Host", &format!("{}:{}",
            host_url.host_str().unwrap(),
            host_url.port_or_known_default().unwrap()))?;
    for (name, value) in &client_request.headers {
        write_header(&mut buf, name, value)?;
    }
    match client_request.body {
        ClientRequestBody::None => {},
        ClientRequestBody::Json(data) => {
            writeln!(&mut buf, "")?;
            buf.set_color(ColorSpec::new().set_fg(Some(Color::Green)))?;
            write!(&mut buf, "{}", pprint_json(&data))?;
            buf.set_color(ColorSpec::new().set_reset(true))?;
            writeln!(&mut buf, "")?;
        },
        ClientRequestBody::FileContent(path) => {
            writeln!(&mut buf, "")?;
            buf.set_color(ColorSpec::new().set_fg(Some(Color::Green)).set_dimmed(true))?;
            write!(&mut buf, "<FILE CONTENT: {}>", path.to_string_lossy())?;
            buf.set_color(ColorSpec::new().set_reset(true))?;
            writeln!(&mut buf, "")?;
        },
        ClientRequestBody::StdIn => {
            writeln!(&mut buf, "")?;
            buf.set_color(ColorSpec::new().set_fg(Some(Color::Green)).set_dimmed(true))?;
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

pub fn display_request_curl(cfg: &Config, client_request: ClientRequest) {
    let mut cl = String::from("curl");
    // if !matches!(&client_request.method, ClientRequestMethod::GET) {
        let method = request_method_name(&client_request);
        cl.push_str(" -X ");
        cl.push_str(&method);
    // }
    if let Some(timeout) = cfg.client.timeout {
        cl.push_str(" --connect-timeout ");
        cl.push_str(&timeout.to_string());
    }
    for (name, value) in &client_request.headers {
        cl.push_str(" -H \"");
        cl.push_str(name);
        cl.push_str(": ");
        cl.push_str(value);
        cl.push('"');
    }
    match client_request.body {
        ClientRequestBody::None => {},
        ClientRequestBody::Json(data) => {
            cl.push_str(" -H \"Content-Type: application/json\"");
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
            cl.push_str(" -d \"");
            cl.push_str(&json);
            cl.push('"');
        },
        ClientRequestBody::FileContent(path) => {
            cl.push_str(" --data-binary \"@");
            cl.push_str(&path.to_string_lossy());
            cl.push('"');
        },
        ClientRequestBody::StdIn => {
            cl.push_str(" --data-binary @-")
        },
    }
    cl.push(' ');
    let request_url = build_request_url(cfg, &client_request.route);
    cl.push_str(&request_url);

    println!("{}", cl);
}