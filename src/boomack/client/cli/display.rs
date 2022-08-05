use clap::{Args, ArgGroup};
use serde::{Serialize};
use super::super::config::Config;
use super::super::structs::*;
use super::super::display::{display_text, display_url, display_file, display_stdin};
use super::{file_url, has_local_host, source_auto_content_uf};

pub struct DisplayCommand<'l> {
    pub location: Option<&'l str>,
    pub auto_content: Option<&'l str>,
    pub text_input: Option<&'l str>,
    pub url_input: Option<&'l str>,
    pub file_input: Option<&'l str>,
    pub no_file_url: bool,
    pub content_type: Option<&'l str>,
    pub extend: Option<&'l str>,
    pub prepend: bool,
    pub append: bool,
    pub cache: Option<&'l str>,
    pub embed : bool,
    pub presets: Vec<&'l str>,
    pub options: Vec<&'l str>,
    // pub raw: bool,
    pub debug: bool,
}

#[derive(Debug, Args, Serialize)]
#[clap(group(ArgGroup::new("input").args(&["text-input", "url-input", "file-input"])))]
pub struct DisplaySubCommandArguments {

    #[clap(short = 'l', long = "location",
           help = "Panel and slot: E. g. 'my-panel/slot-a'")]
    pub location: Option<String>,

    #[clap(help = "Auto content: URL, filename, or text")]
    pub auto_content: Option<String>,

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
           help = "One or more IDs of presets to apply",
           takes_value = true, multiple_values = true, multiple_occurrences = true)]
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

impl DisplaySubCommandArguments {
    pub fn get_display_command(&self) -> DisplayCommand {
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

pub fn dispatch_display_command(cfg: &Config, cmd: &DisplayCommand) -> i32 {
    let mut text_arg: Option<&str> = cmd.text_input.as_deref();
    let mut url_arg: Option<&str> = cmd.url_input.as_deref();
    let mut file_arg: Option<&str> = cmd.file_input.as_deref();

    if text_arg.is_none() && url_arg.is_none() && file_arg.is_none() {
        source_auto_content_uf(&cmd.auto_content, &mut text_arg, &mut url_arg, &mut file_arg);
    }

    let mut stdin_consumed = false;
    let options: JsonMap;
    {
        let option_layers = cmd.options.clone().into_iter()
            .map(|o| parse_structure(&o, true, &mut stdin_consumed, Some(parse_kvp_lines)));
        options = merge_layers(option_layers);
    }

    if cfg.is_verbose() {
        trace!(cfg, "DISPLAY OPTIONS: {}", pprint_json(&options));
    }

    if let Some(text_input) = text_arg {
        trace!(cfg, "Text request");
        display_text(cfg, cmd, options, text_input);
    } else if let Some(file_input) = file_arg {
        if !cmd.no_file_url && has_local_host(&cfg.server.get_api_url()) {
            let file_url = file_url(file_input);
            trace!(cfg, "File request as file URL: {}", file_url);
            display_url(cfg, cmd, options, &file_url);
        } else {
            trace!(cfg, "File request as stream: {}", file_input);
            display_file(cfg, cmd, options, file_input);
        }
    } else if let Some(url_input) = url_arg {
        trace!(cfg, "URL request: {}", url_input);
        display_url(cfg, cmd, options, url_input);
    } else {
        trace!(cfg, "Trying to read from STDIN");
        if stdin_consumed {
            panic!("Can not read display content from STDIN, because STDIN was already consumed for an option");
        }
        display_stdin(cfg, cmd, options);
    }

    return 0;
}
