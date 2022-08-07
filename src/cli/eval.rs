use clap::{Args};
use serde::{Serialize};
use boomack::client::eval::{
    EvalParameters,
    eval_text_request,
    eval_file_request,
    eval_stdin_request,
};
use super::{CliConfig, source_auto_content_f, run_request};

pub struct EvalCommand<'l> {
    pub location: Option<&'l str>,
    pub code: Option<&'l str>,
}

impl<'l> EvalCommand<'l> {
    pub fn to_parameters(&self) -> EvalParameters<'l> {
        EvalParameters {
            panel: self.location,
        }
    }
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

    let params = cmd.to_parameters();
    let request = if let Some(text_input) = text_content {
        trace!(cfg, "JavaScript from text string");
        eval_text_request(&cfg.api, &params, text_input)
    } else if let Some(file_input) = file_content {
        trace!(cfg, "JavaScript form file: {}", file_input);
        eval_file_request(&cfg.api, &params, file_input)
    } else {
        trace!(cfg, "Trying to read JavaScript from STDIN");
        eval_stdin_request(&cfg.api, &params)
    };

    run_request(cfg, request);

    return 0;
}
