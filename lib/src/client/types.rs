//! Functions to create
//! [`ClientRequest`](../api/struct.ClientRequest.html) instances
//! for managing media types

use super::json::JsonMap;
use super::api::ClientRequest;

pub fn get_type_ids_request() -> ClientRequest {
    ClientRequest::get(format!("types"))
}

pub fn get_type_request(id: &str) -> ClientRequest {
    ClientRequest::get(format!("types/{}", id))
}

pub fn set_type_request(id: &str, options: JsonMap) -> ClientRequest {
    let mut req = ClientRequest::put(format!("types/{}", id));
    req.set_json_body(options);
    req
}

pub fn delete_type_request(id: &str) -> ClientRequest {
    ClientRequest::delete(format!("types/{}", id))
}
