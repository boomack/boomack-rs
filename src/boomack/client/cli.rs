use regex::Regex;
use clap::{Parser, ArgGroup};
use super::display::{display_text, display_file};

const HTTP_URL_PATTERN: &str = r"https?://(?:[a-zA-Z]|[0-9]|[$-_@.&+]|[!*\(\),]|(?:%[0-9a-fA-F][0-9a-fA-F]))+";

const DEFAULT_API_URL: &str = "http://127.0.0.1:3000";

fn is_http_url(url: &str) -> bool {
    let re = Regex::new(HTTP_URL_PATTERN).unwrap();
    return re.is_match(url);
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
                let file_path = std::path::Path::new(&auto_content);
                if file_path.is_file() {
                    file_arg = Some(auto_content);
                } else {
                    text_arg = Some(auto_content);
                }
            }
        }
    }

    if let Some(text_input) = text_arg {
        println!("Text Request: {}", text_input);
        let response_body = display_text(&args, text_input);
        let response_string = response_body.unwrap_or(String::from("No Response Body"));
        if !response_string.is_empty() {
            println!("Response: {}", response_string);
        }
        return 0;
    }
    if let Some(file_input) = file_arg {
        println!("File Request: {}", file_input);
        let response_body = display_file(&args, file_input);
        let response_string = response_body.unwrap_or(String::from("No Response Body"));
        if !response_string.is_empty() {
            println!("Response: {}", response_string);
        }
        return 0;
    }
    if let Some(url_input) = url_arg {
        println!("URL Request: {}", url_input);
        return 0;
    }
    println!("No Content At ALL! Should try reading from STDIN...");
    return 1;
}
