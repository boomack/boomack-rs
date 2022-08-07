use clap::{Args};
use serde::{Serialize};
use boomack::client::eval::{
    eval_text_request,
    eval_file_request,
    eval_stdin_request,
};
use super::{CliConfig, source_auto_content_f};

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

pub fn dispatch_eval_command(cfg: &CliConfig, cmd: &EvalCommand) -> i32 {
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

fn eval_text(cfg: &CliConfig, cmd: &EvalCommand, text_input: &str) {

}

fn eval_file(cfg: &CliConfig, cmd: &EvalCommand, file_input: &str) {

}

fn eval_stdin(cfg: &CliConfig, cmd: &EvalCommand) {

}