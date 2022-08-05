use std::path::PathBuf;
use super::config::{Config};
use super::structs::*;
use super::api::*;

pub struct EvalParameters<'l> {
    pub panel: Option<&'l str>,
}

fn init_eval_request_body(p: &EvalParameters) -> JsonMap
{
    let mut req = JsonMap::new();
    let panel = p.panel.as_deref();

    if let Some(panel_id) = panel {
        set_json_str_value(&mut req, "panel", panel_id);
    }
    req
}

fn build_eval_json_request(body: JsonMap) -> ClientRequest {
    let mut req = ClientRequest::post(String::from("eval"));
    req.set_json_body(body);
    req
}

pub fn eval_text_request(cfg: &Config, p: &EvalParameters, text: &str)
    -> ClientRequest
{
    let mut body = init_eval_request_body(p);
    set_json_str_value(&mut body, "script", text);
    let mut req = build_eval_json_request(body);
    prep_request(cfg, &mut req);
    req
}

fn build_stream_eval_request_route(p: &EvalParameters) -> String {
    let panel = p.panel.as_deref();
    let mut route = String::from("panels/");
    route.push_str(panel.unwrap_or("default"));
    route.push_str("/eval");
    route
}

fn build_stream_eval_request(p: &EvalParameters) -> ClientRequest
{
    let route = build_stream_eval_request_route(p);
    let mut req = ClientRequest::post(route);
    req.set_header("Content-Type", "application/javascript");
    req
}

pub fn eval_file_request(cfg: &Config, p: &EvalParameters, filename: &str)
    -> ClientRequest
{
    let mut req = build_stream_eval_request(p);
    req.set_file_body(PathBuf::from(filename));
    prep_request(cfg, &mut req);
    req
}

pub fn eval_stdin_request(cfg: &Config, p: &EvalParameters)
    -> ClientRequest
{
    let mut req = build_stream_eval_request(p);
    req.set_stdin_body();
    prep_request(cfg, &mut req);
    req
}
