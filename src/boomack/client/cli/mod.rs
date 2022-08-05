use std::path::{Path};
use std::env::{current_dir};
use std::net::{Ipv4Addr, Ipv6Addr};
use http_types::url::{Url, Host};
use clap::{Parser, ArgGroup, Subcommand};
use serde::{Serialize};

use super::config::Config;
use display::{DisplayCommand, DisplaySubCommandArguments, dispatch_display_command};
use eval::{EvalSubCommandArguments, dispatch_eval_command};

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

#[derive(Debug, Parser, Serialize)]
#[clap(author, version, about)]
#[clap(propagate_version = true)]
#[clap(group(ArgGroup::new("input").args(&["text-input", "url-input", "file-input"])))]
pub struct CommandLineArgs {

    #[clap(long = "api",
           // help_heading = "GLOBAL",
           help = "Base URL of the Boomack server. Defaults to http://localhost:3000")]
    pub api_url: Option<String>,

    #[clap(long = "config",
           help = "One or more paths to configuration files",
           takes_value = true, multiple_values = true, multiple_occurrences = true)]
    pub config_files: Vec<String>,

    #[clap(long = "token",
           help = "An authentication token for API access")]
    pub token: Option<String>,

    #[clap(long = "dry",
           help = "Do not send, but print the HTTP request as plain text",
           takes_value = false)]
    pub dry: bool,

    #[clap(long = "curl",
           help = "Do not send, but print the request in cURL syntax",
           takes_value = false)]
    pub curl: bool,

    #[clap(long = "no-color",
           help = "Do not use colors, when printing request with --dry or --curl",
           takes_value = false)]
    pub no_color: bool,

    #[clap(long = "verbose",
           help = "Display additional output",
           takes_value = false)]
    pub verbose: bool,

    #[clap(subcommand)]
    pub command: Option<Commands>,

    // ---- A copy of all arguments from DisplaySubCommandArgs ----

    #[clap(short = 'l', long = "location",
           help_heading = "DISPLAY OPTIONS",
           help = "Panel and slot: E. g. 'my-panel/slot-a'")]
    location: Option<String>,

    #[clap(help_heading = "DISPLAY ARGS",
           help = "Auto content: URL, filename, or text")]
    auto_content: Option<String>,

    #[clap(id = "text-input", short = 's', long = "string",
           help_heading = "DISPLAY OPTIONS",
           help = "Text content")]
    text_input: Option<String>,

    #[clap(id = "url-input", short = 'u', long = "url",
           help_heading = "DISPLAY OPTIONS",
           help = "URL content")]
    url_input: Option<String>,

    #[clap(id = "file-input", short = 'f', long = "file", value_name = "PATH",
           help_heading = "DISPLAY OPTIONS",
           help = "File content")]
    file_input: Option<String>,

    #[clap(long = "no-file-url",
        help_heading = "DISPLAY OPTIONS",
        help = "Prevents passing a file:// URL in case a file is displayed and the server is localhost",
        takes_value = false)]
    no_file_url: bool,

    #[clap(short = 't', long = "type", value_name = "MIME_TYPE",
           help_heading = "DISPLAY OPTIONS",
           help = "MIME type of the content")]
    content_type: Option<String>,

    #[clap(short = 'x', long = "extend", value_name = "POSITION",
           help_heading = "DISPLAY OPTIONS",
           help = "Position where to add to existing content in the target slot",
           possible_values = ["start", "end"])]
    extend: Option<String>,

    #[clap(long = "prepend",
           help_heading = "DISPLAY OPTIONS",
           help = "Same as --extend start",
           takes_value = false)]
    prepend: bool,

    #[clap(long = "append",
           help_heading = "DISPLAY OPTIONS",
           help = "Same as --extend end",
           takes_value = false)]
    append: bool,

    #[clap(short = 'c', long ="cache", value_name = "MODE",
           help_heading = "DISPLAY OPTIONS",
           help = "Specifies the intended caching on the server",
           possible_values = ["auto", "memory", "file"])]
    cache: Option<String>,

    #[clap(short = 'e', long = "embed",
           help_heading = "DISPLAY OPTIONS",
           help = "A switch to state the intention, \
                   that the media content should be embedded \
                   into the HTML and not referenced as a resource",
           takes_value = false)]
    embed : bool,

    #[clap(short = 'p', long = "presets", value_name = "PRESET",
           help_heading = "DISPLAY OPTIONS",
           help = "One or more IDs of presets to apply",
           takes_value = true, multiple_values = true, multiple_occurrences = true)]
    presets: Vec<String>,

    #[clap(short = 'o', long = "options", value_name="OPTION",
           help_heading = "DISPLAY OPTIONS",
           help = "Options as key=value pair(s) or as a YAML map",
           takes_value = true, multiple_values = true, multiple_occurrences = true)]
    options: Vec<String>,

    // #[clap(short = 'r', long = "raw",
    //        help_heading = "DISPLAY OPTIONS",
    //        help = "Send content directly as JSON request. Ignores all options but --string and --file.",
    //        takes_value = false)]
    // raw: bool,

    #[clap(long = "debug",
           help_heading = "DISPLAY OPTIONS",
           help = "Display debug information instead of the actual media item",
           takes_value = false)]
    debug: bool,

    // ---------------------------------------
}

impl CommandLineArgs {
    pub fn build_config(&self) -> Config {
        let mut cfg = Config::new();
        cfg.server.url = self.api_url.as_deref().map(String::from);
        cfg.client.token = self.token.as_deref().map(String::from);
        cfg.dry = Some(self.dry);
        cfg.curl = Some(self.curl);
        cfg.no_color = Some(self.no_color);
        cfg.verbose = Some(self.verbose);
        // println!("ENV: {:?}", Config::from_env());
        cfg.fill_gaps_with(&Config::from_env());
        if !cfg.is_complete() {
            cfg.load_unknown_config_files(&self.config_files);
        }
        if !cfg.is_complete() {
            cfg.load_known_config_files();
        }
        cfg
    }

    fn get_display_command(&self) -> DisplayCommand {
        DisplayCommand {
            location: self.location.as_deref(),
            auto_content: self.auto_content.as_deref(),
            text_input: self.text_input.as_deref(),
            url_input: self.url_input.as_deref(),
            file_input: self.file_input.as_deref(),
            no_file_url: self.no_file_url,
            content_type: self.content_type.as_deref(),
            extend: self.extend.as_deref(),
            prepend: self.prepend,
            append: self.append,
            cache: self.cache.as_deref(),
            embed: self.embed,
            presets: self.presets.iter().map(|x| x.as_ref()).collect(),
            options: self.options.iter().map(|x| x.as_ref()).collect(),
            debug: self.debug,
        }
    }
}

#[derive(Debug, Subcommand, Serialize)]
pub enum Commands {
    #[clap(about = "Display media content")]
    Display(DisplaySubCommandArguments),

    #[clap(about = "Evaluate JavaScript code inside a panel")]
    Eval(EvalSubCommandArguments),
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

pub fn dispatch_command(args: &CommandLineArgs, cfg: &Config) -> i32 {
    if let Some(command) = &args.command {
        match command {
            Commands::Display(cmd) => dispatch_display_command(cfg, &cmd.get_display_command()),
            Commands::Eval(cmd) => dispatch_eval_command(cfg, &cmd.get_eval_command()),
        }
    } else {
        dispatch_display_command(cfg, &args.get_display_command())
    }
}

fn source_auto_content_uf<'t>(content: &'t Option<&str>, text: &mut Option<&'t str>, url: &mut Option<&'t str>, filename: &mut Option<&'t str>) {
    if let Some(content) = content.as_deref() {
        // check in order of effort
        if is_http_url(content) {
            *url = Some(content);
        } else {
            let file_path = Path::new(&content);
            if file_path.is_file() {
                *filename = Some(content);
            } else {
                *text = Some(content);
            }
        }
    }
}

fn source_auto_content_f<'t>(content: &'t Option<&str>, text: &mut Option<&'t str>, filename: &mut Option<&'t str>) {
    if let Some(content) = content.as_deref() {
        let file_path = Path::new(&content);
        if file_path.is_file() {
            *filename = Some(content);
        } else {
            *text = Some(content);
        }
    }
}

pub mod display;
pub mod eval;
