use super::json::{JsonMap};
use super::api::{ClientRequest};

pub fn get_panel_ids_request() -> ClientRequest {
    ClientRequest::get(format!("panels"))
}

pub fn get_panel_layout_request(panel_id: Option<&str>) -> ClientRequest {
    ClientRequest::get(format!("panels/{}/layout",
        panel_id.unwrap_or("default")))
}

pub fn set_panel_layout_request(panel_id: Option<&str>, layout: JsonMap) -> ClientRequest {
    let mut req = ClientRequest::put(format!("panels/{}/layout",
        panel_id.unwrap_or("default")));
    req.set_json_body(layout);
    req
}

pub fn delete_panel_request(panel_id: Option<&str>) -> ClientRequest {
    ClientRequest::delete(format!("panels/{}",
        panel_id.unwrap_or("default")))
}

pub fn clear_panel_request(panel_id: Option<&str>) -> ClientRequest {
    ClientRequest::post(format!("panels/{}/clear",
        panel_id.unwrap_or("default")))
}
