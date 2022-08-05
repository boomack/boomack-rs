use std::path::PathBuf;
use super::cli::eval::{EvalCommand};
use super::config::{Config};
use super::structs::*;
use super::api::*;

fn init_eval_request_body(
    cmd: &EvalCommand) -> JsonMap
{
    let mut req = JsonMap::new();
    let panel = cmd.location.as_deref();

    if let Some(panel_id) = panel {
        set_json_str_value(&mut req, "panel", panel_id);
    }
    req
}

fn eval_json_request(cfg: &Config, body: JsonMap) {
    let mut req = ClientRequest::post(String::from("eval"));
    req.set_json_body(body);
    run_request(cfg, req)
}

pub fn eval_text(
    cfg: &Config, cmd: &EvalCommand,
    text: &str)
{
    let mut body = init_eval_request_body(cmd);
    set_json_str_value(&mut body, "script", text);
    eval_json_request(cfg, body)
}

fn build_stream_eval_request_route(cmd: &EvalCommand) -> String {
    let panel = cmd.location.as_deref();
    let mut route = String::from("panels/");
    route.push_str(panel.unwrap_or("default"));
    route.push_str("/eval");
    route
}

fn build_stream_eval_request(cmd: &EvalCommand) -> ClientRequest
{
    let route = build_stream_eval_request_route(cmd);
    let mut req = ClientRequest::post(route);
    req.set_header("Content-Type", "application/javascript");
    req
}

pub fn eval_file(cfg: &Config, cmd: &EvalCommand, filename: &str)
{
    let mut req = build_stream_eval_request(cmd);
    req.set_file_body(PathBuf::from(filename));
    run_request(cfg, req);
}

pub fn eval_stdin(cfg: &Config, cmd: &EvalCommand)
{
    let mut req = build_stream_eval_request(cmd);
    req.set_stdin_body();
    run_request(cfg, req);
}
