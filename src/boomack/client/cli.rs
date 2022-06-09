use std::string::{String};
use std::path::{Path};
use std::env::{current_dir};
use std::net::{Ipv4Addr, Ipv6Addr};
use http_types::url::{Url, Host};
use clap::{Parser, ArgGroup};
use super::display::{display_text, display_url, display_file, display_stdin};

const DEFAULT_API_URL: &str = "http://127.0.0.1:3000";

fn as_url(url_str: &str) -> Option<Url> {
    match Url::parse(url_str) {
        Ok(url) => Some(url),
        Err(_) => None
    }
}

fn is_http_url(url_str: &str) -> bool {
    as_url(url_str).map_or(false,
        |url| url.scheme() == "http" || url.scheme() == "https")
}

fn host_is_local(url: &Url) -> bool {
    url.host().map_or(false,
        |host| match host {
            Host::Domain(dn) => dn == "localhost",
            Host::Ipv4(ipv4) => ipv4 == Ipv4Addr::LOCALHOST,
            Host::Ipv6(ipv6) => ipv6 == Ipv6Addr::LOCALHOST,
        })
}

fn has_local_host(url_str: &str) -> bool {
    as_url(url_str).map_or(false, |url| host_is_local(&url))
}

#[derive(Debug, Parser)]
#[clap(author, version, about)]
#[clap(group(ArgGroup::new("input").args(&["text", "url", "file"])))]
pub struct CommandLineArgs {

    #[clap(long = "api", default_value_t=String::from(DEFAULT_API_URL),
           help = "Base URL of the Boomack server")]
    pub api_url: String,

    #[clap(short, long,
           help = "Panel and slot: E. g. 'my-panel/slot-a'")]
    pub location: Option<String>,

    #[clap(short = 's', long = "string",
           help = "Text content")]
    pub text: Option<String>,

    #[clap(short = 'u', long = "url",
           help = "URL content")]
    pub url: Option<String>,

    #[clap(short = 'f', long = "file", value_name="PATH",
           help = "File content")]
    pub file: Option<String>,

    #[clap(help = "Auto content: URL, filename, or text")]
    pub auto_content: Option<String>,

    #[clap(short = 't', long = "type", value_name="MIME_TYPE",
           help = "MIME type of the content")]
    pub content_type: Option<String>,
}

pub fn parse_cli_args() -> CommandLineArgs {
    CommandLineArgs::parse()
}

fn absolute_file_path(file_path: &str) -> String {
    let path = Path::new(file_path);
    if path.is_relative() {
        if let Ok(cwd) = current_dir() {
            return String::from(
                cwd.join(path).to_str().unwrap_or(file_path));
        }
    }
    String::from(file_path)
}

fn file_url(file_path: &str) -> String {
    let mut result = String::from("file://");
    result += &absolute_file_path(file_path);
    result
}

pub fn dispatch_display_command(args: &CommandLineArgs) -> i32 {
    let mut text_arg: Option<&str> = args.text.as_deref();
    let mut url_arg: Option<&str> = args.url.as_deref();
    let mut file_arg: Option<&str> = args.file.as_deref();

    if text_arg.is_none() && url_arg.is_none() && file_arg.is_none() {
        if let Some(auto_content) = args.auto_content.as_deref() {
            // check in order of effort
            if is_http_url(auto_content) {
                url_arg = Some(auto_content);
            } else {
                let file_path = Path::new(&auto_content);
                if file_path.is_file() {
                    file_arg = Some(auto_content);
                } else {
                    text_arg = Some(auto_content);
                }
            }
        }
    }

    let response_body: Option<String>;

    if let Some(text_input) = text_arg {
        // println!("Text Request: {}", text_input);
        response_body = display_text(&args, text_input);
    } else if let Some(file_input) = file_arg {
        response_body = if has_local_host(&args.api_url) {
            println!("File Request as File URL: {}", file_input);
            display_url(&args, &file_url(file_input))
        } else {
            println!("File Request as Stream: {}", file_input);
            display_file(&args, file_input)
        }
    } else if let Some(url_input) = url_arg {
        // println!("URL Request: {}", url_input);
        response_body = display_url(&args, url_input);
    } else {
        // println!("Try reading from STDIN...");
        response_body = display_stdin(&args);
    }

    let response_string = response_body.unwrap_or(String::from("No Response Body"));
    if !response_string.is_empty() {
        println!("Response: {}", response_string);
    }

    return 0;
}
