use clap::{Args};
use serde::{Serialize};
use super::super::config::Config;
use super::super::eval::{eval_text, eval_file, eval_stdin};
use super::{source_auto_content_f};

pub struct EvalCommand<'l> {
    pub location: Option<&'l str>,
    pub code: Option<&'l str>,
}

#[derive(Debug, Args, Serialize)]
pub struct EvalSubCommandArguments {

    #[clap(short = 'l', long = "location", alias = "target",
    help = "Target panel: E. g. 'my-panel'")]
    pub location: Option<String>,

    #[clap(help = "Filename or text with JavaScript")]
    pub code: Option<String>,
}

impl EvalSubCommandArguments {
    pub fn get_eval_command(&self) -> EvalCommand {
        EvalCommand {
            location: self.location.as_deref(),
            code: self.code.as_deref(),
        }
    }
}

pub fn dispatch_eval_command(cfg: &Config, cmd: &EvalCommand) -> i32 {
    let mut text_content: Option<&str> = None;
    let mut file_content: Option<&str> = None;

    source_auto_content_f(&cmd.code, &mut text_content, &mut file_content);

    if let Some(text_input) = text_content {
        trace!(cfg, "JavaScript from text string");
        eval_text(cfg, cmd, text_input);
    } else if let Some(file_input) = file_content {
        trace!(cfg, "JavaScript form file: {}", file_input);
        eval_file(cfg, cmd, file_input);
    } else {
        trace!(cfg, "Trying to read JavaScript from STDIN");
        eval_stdin(cfg, cmd);
    }

    return 0;
}
