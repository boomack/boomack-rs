use std::time::Duration;
use std::sync::Arc;
use ureq::{Agent, AgentBuilder};
use native_tls::TlsConnector;
use super::cli::CommandLineArgs;

pub fn build_request_url(args: &CommandLineArgs, route: &str) -> String {
    let mut url = args.api_url.clone();
    if !url.ends_with('/') { url.push('/'); }
    url.push_str("v1/");
    url.push_str(if route.starts_with('/') { &route[1..] } else { route });
    url
}

pub fn init_agent() -> Agent {
    let tls_connector = Arc::new(TlsConnector::new().unwrap());
    AgentBuilder::new()
        .timeout(Duration::from_secs(5))
        .tls_connector(tls_connector.clone())
        .build()
}

pub fn parse_location(location: Option<&str>) -> (Option<&str>, Option<&str>) {
    match location {
        Some(location) if location.contains('/') => {
            let s = location.find('/').unwrap();
            let panel_id = &location[..s];
            let slot_id = &location[s+1..];
            (if panel_id.is_empty() { None } else { Some(panel_id) },
             if slot_id.is_empty() { None } else { Some(slot_id) })
        },
        Some(slot) => { (None, Some(slot)) },
        None => { (None, None) },
    }
}

pub type JsonMap = serde_json::Map<String, serde_json::Value>;

pub fn set_json_value(map: &mut JsonMap, key: &str, value: &str)
{
    map.insert(String::from(key), serde_json::Value::String(String::from(value)));
}
