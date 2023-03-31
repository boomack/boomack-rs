use boomack::client::config::Config;
use boomack::client::json::*;
use boomack::client::display::{ DisplayParameters, display_text_request };
use boomack::client::api::{ ClientRequest, send_request };

fn build_config() -> Config {
    let mut cfg = Config::new();
    // you can use different sources to set up the configuration
    // start with the sources having the highest priority
    // then fill gaps left from sources with lower priority

    // explicit configuration values, could come from command line arguments
    cfg.client.format = Some(String::from("text/plain"));

    // usually environment variables are next in line
    cfg.fill_gaps_with(&Config::from_env());

    // load one or more specific configuration file
    //let config_files = vec![String::from("my-config-file.yaml")];
    //cfg.load_unknown_config_files(&config_files);

    // load the default config files from user profile and current working directory:
    // - boomack[.json|.yaml|.yml] from current working directory
    // - .boomack[.json|.yaml|.yml] from user profile
    // - boomack-server[.json|.yaml|.yml] from current working directory
    // - .boomack-server[.json|.yaml|.yml] from user profile
    cfg.load_known_config_files();

    // and at last, load the default media type mappings
    cfg.load_default_media_types();

    return cfg;
}

fn prepare_request() -> ClientRequest {
    // prepare the display options
    let mut display_options = JsonMap::new();
    set_json_str_value(&mut display_options, "background", "#AAFFCC44");
    set_json_bool_value(&mut display_options, "debug", false);

    // prepare display parameters with the display options
    let display_params = DisplayParameters {
        panel: Some("default"),
        slot: None,
        content_type: Some("text/markdown"),
        title: Some("Example"),
        presets: Vec::new(),
        options: display_options,
    };

    // create the request with some text content
    let markdown = r##"
# Headline
Hello World!

This is an example showing...

* Request Configuration
* Display Options
* Display Parameters
* Sending the Request
"##;

    display_text_request(&display_params, markdown)
}

fn main() {
    // first prepare the configuration for HTTP requests
    let cfg = build_config();

    // then build the client request
    let mut request = prepare_request();

    // set the accepted response format from the configuration
    request.set_header("Accept", cfg.client.get_format());

    // send the request
    let result = send_request(&cfg, &request);

    // handle the result
    match result {
        Ok(response) => {
            println!("STATUS: [{}] {}", response.status(), response.status_text());
            if response.status() != 204 {
                print!("RESPONSE:\n{}\n", response.into_string().unwrap());
            }
        },
        Err(err) => {
            println!("ERROR: {}", err.to_string());
        },
    };
}