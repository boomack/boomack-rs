use std::string::{String};
use std::path::{Path};
use std::env::{current_dir};
use std::net::{Ipv4Addr, Ipv6Addr};
use http_types::url::{Url, Host};
use clap::{Parser, ArgGroup};
use super::structs::*;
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
#[clap(group(ArgGroup::new("input").args(&["text-input", "url-input", "file-input"])))]
pub struct CommandLineArgs {

    #[clap(long = "api",
           help = "Base URL of the Boomack server",
           default_value_t=String::from(DEFAULT_API_URL))]
    pub api_url: String,

    #[clap(short = 'l', long = "location",
           help = "Panel and slot: E. g. 'my-panel/slot-a'")]
    pub location: Option<String>,

    #[clap(id = "text-input", short = 's', long = "string",
           help = "Text content")]
    pub text_input: Option<String>,

    #[clap(id = "url-input", short = 'u', long = "url",
           help = "URL content")]
    pub url_input: Option<String>,

    #[clap(id = "file-input", short = 'f', long = "file", value_name = "PATH",
           help = "File content")]
    pub file_input: Option<String>,

    #[clap(long = "no-file-url",
           help = "Prevents passing a file:// URL in case a file is displayed and the server is localhost",
           takes_value = false)]
    pub no_file_url: bool,

    #[clap(help = "Auto content: URL, filename, or text")]
    pub auto_content: Option<String>,

    #[clap(short = 't', long = "type", value_name = "MIME_TYPE",
           help = "MIME type of the content")]
    pub content_type: Option<String>,

    #[clap(short = 'x', long = "extend", value_name = "POSITION",
           help = "Position where to add to existing content in the target slot",
           possible_values = ["start", "end"])]
    pub extend: Option<String>,

    #[clap(long = "prepend",
           help = "Same as --extend start",
           takes_value = false)]
    pub prepend: bool,

    #[clap(long = "append",
           help = "Same as --extend end",
           takes_value = false)]
    pub append: bool,

    #[clap(short = 'c', long ="cache", value_name = "MODE",
           help = "Specifies the intended caching on the server",
           possible_values = ["auto", "memory", "file"])]
    pub cache: Option<String>,

    #[clap(short = 'e', long = "embed",
           help = "A switch to state the intention, \
                   that the media content should be embedded \
                   into the HTML and not referenced as a resource",
           takes_value = false)]
    pub embed : bool,

    #[clap(short = 'p', long = "presets", value_name = "PRESET",
           help = "One or more IDs of presets to apply")]
    pub presets: Vec<String>,

    #[clap(short = 'o', long = "options", value_name="OPTION",
           help = "Options as key=value pair(s) or as a YAML map",
           takes_value = true, multiple_values = true, multiple_occurrences = true)]
    pub options: Vec<String>,

    // #[clap(short = 'r', long = "raw",
    //        help = "Send content directly as JSON request. Ignores all options but --string and --file.",
    //        takes_value = false)]
    // pub raw: bool,

    #[clap(long = "debug",
           help = "Display debug information instead of the actual media item",
           takes_value = false)]
    pub debug: bool,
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
    // println!("RAW OPTIONS: {:?}", args.options);

    let mut text_arg: Option<&str> = args.text_input.as_deref();
    let mut url_arg: Option<&str> = args.url_input.as_deref();
    let mut file_arg: Option<&str> = args.file_input.as_deref();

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

    let mut stdin_consumed = false;
    let options: JsonMap;
    {
        let option_layers = args.options.clone().into_iter()
            .map(|o| parse_structure(&o, true, &mut stdin_consumed, Some(parse_kvp_lines)));
        options = merge_layers(option_layers);
        // println!("OPTIONS: {:?}", options);
    }

    let response_body: Option<String>;

    if let Some(text_input) = text_arg {
        // println!("Text Request: {}", text_input);
        response_body = display_text(&args, options, text_input);
    } else if let Some(file_input) = file_arg {
        response_body = if !args.no_file_url && has_local_host(&args.api_url) {
            // println!("File Request as File URL: {}", file_input);
            display_url(&args, options, &file_url(file_input))
        } else {
            // println!("File Request as Stream: {}", file_input);
            display_file(&args, options, file_input)
        }
    } else if let Some(url_input) = url_arg {
        // println!("URL Request: {}", url_input);
        response_body = display_url(&args, options, url_input);
    } else {
        // println!("Try reading from STDIN...");
        if stdin_consumed {
            panic!("Can not read display content from STDIN, because STDIN was already consumed for an option");
        }
        response_body = display_stdin(&args, options);
    }

    let response_string = response_body.unwrap_or(String::from("No Response Body"));
    if !response_string.is_empty() {
        println!("Response: {}", response_string);
    }

    return 0;
}
