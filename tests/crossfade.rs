use serde_json::Value;
use talune_protocol::payloads::{CrossfadeGetResult, CrossfadeSetParams};
use talune_protocol::{methods, Message};

const SET_REQUEST: &str = include_str!("../fixtures/requests/crossfade.set.json");
const SET_RESPONSE: &str = include_str!("../fixtures/responses/crossfade.set.json");
const GET_REQUEST: &str = include_str!("../fixtures/requests/crossfade.get.json");
const GET_RESPONSE: &str = include_str!("../fixtures/responses/crossfade.get.json");

fn params_of(fixture: &str) -> Value {
    let Message::Request(request) = Message::parse(fixture).unwrap() else {
        panic!("request esperado");
    };
    request.params
}

fn result_of(fixture: &str) -> Value {
    let Message::Response(response) = Message::parse(fixture).unwrap() else {
        panic!("response esperado");
    };
    response.result.unwrap()
}

#[test]
fn set_fixtures_are_typed() {
    let Message::Request(request) = Message::parse(SET_REQUEST).unwrap() else {
        panic!("request esperado");
    };
    assert_eq!(request.method, methods::CROSSFADE_SET);
    let params: CrossfadeSetParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.ms, 2000);

    let Message::Response(response) = Message::parse(SET_RESPONSE).unwrap() else {
        panic!("response esperado");
    };
    assert_eq!(response.method.as_deref(), Some(methods::CROSSFADE_SET));
    assert!(response.error.is_none());
}

#[test]
fn get_fixtures_are_typed() {
    let Message::Request(request) = Message::parse(GET_REQUEST).unwrap() else {
        panic!("request esperado");
    };
    assert_eq!(request.method, methods::CROSSFADE_GET);

    let result: CrossfadeGetResult = serde_json::from_value(result_of(GET_RESPONSE)).unwrap();
    assert_eq!(result.ms, 2000);
    assert_eq!(params_of(GET_REQUEST), serde_json::json!({}));
}

#[test]
fn methods_are_announced() {
    assert!(methods::ALL.contains(&methods::CROSSFADE_SET));
    assert!(methods::ALL.contains(&methods::CROSSFADE_GET));
}
