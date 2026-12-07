use serde_json::Value;
use talune_protocol::payloads::{AlbumReview, ArtistBio, CatalogTextParams};
use talune_protocol::{capabilities, methods, Message};

const REVIEW_REQUEST: &str = include_str!("../fixtures/requests/catalog.albumReview.json");
const REVIEW_RESPONSE: &str = include_str!("../fixtures/responses/catalog.albumReview.json");
const BIO_REQUEST: &str = include_str!("../fixtures/requests/catalog.artistBio.json");
const BIO_RESPONSE: &str = include_str!("../fixtures/responses/catalog.artistBio.json");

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
fn review_fixtures_are_typed() {
    let Message::Request(request) = Message::parse(REVIEW_REQUEST).unwrap() else {
        panic!("request esperado");
    };
    assert_eq!(request.method, methods::CATALOG_ALBUM_REVIEW);
    let params: CatalogTextParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.id, "2001");

    let review: AlbumReview = serde_json::from_value(result_of(REVIEW_RESPONSE)).unwrap();
    assert_eq!(review.source, "TiVo");
    assert!(review.text.contains("Resenha"));
}

#[test]
fn bio_fixtures_are_typed() {
    let Message::Request(request) = Message::parse(BIO_REQUEST).unwrap() else {
        panic!("request esperado");
    };
    assert_eq!(request.method, methods::CATALOG_ARTIST_BIO);
    let params: CatalogTextParams = serde_json::from_value(request.params).unwrap();
    assert_eq!(params.id, "1001");

    let bio: ArtistBio = serde_json::from_value(result_of(BIO_RESPONSE)).unwrap();
    assert_eq!(bio.source, "TiVo");
    assert!(bio.text.contains("Bio"));
}

#[test]
fn capabilities_and_methods_are_announced() {
    assert!(capabilities::ALL.contains(&capabilities::CATALOG_BROWSE));
    assert!(methods::ALL.contains(&methods::CATALOG_ALBUM_REVIEW));
    assert!(methods::ALL.contains(&methods::CATALOG_ARTIST_BIO));
}

#[test]
fn missing_text_is_null_not_an_error() {
    let review: Option<AlbumReview> = serde_json::from_value(Value::Null).unwrap();
    assert_eq!(review, None);
    let bio: Option<ArtistBio> = serde_json::from_value(Value::Null).unwrap();
    assert_eq!(bio, None);
    let params: CatalogTextParams = serde_json::from_value(params_of(REVIEW_REQUEST)).unwrap();
    assert_eq!(params.id, "2001");
}

#[test]
fn fixtures_carry_no_secrets() {
    for fixture in [REVIEW_REQUEST, REVIEW_RESPONSE, BIO_REQUEST, BIO_RESPONSE] {
        let lowered = fixture.to_lowercase();
        for forbidden in ["token=", "signature", "x-amz", "bearer", "https://"] {
            assert!(!lowered.contains(forbidden), "fixture contém {forbidden}");
        }
    }
}

#[cfg(feature = "fake")]
mod fake {
    use super::*;
    use serde_json::json;
    use talune_protocol::error_codes;
    use talune_protocol::fake::FakeDaemon;
    use talune_protocol::{Request, Response};

    fn call(daemon: &mut FakeDaemon, method: &str, params: serde_json::Value) -> Response {
        let messages = daemon.handle(Message::Request(Request::new(1, method, params)));
        let Message::Response(response) = messages.into_iter().next().unwrap() else {
            panic!("response esperado");
        };
        response
    }

    #[test]
    fn serves_review_and_typed_errors() {
        let mut daemon = FakeDaemon::new();
        let response = call(
            &mut daemon,
            methods::CATALOG_ALBUM_REVIEW,
            json!({"id": "2001"}),
        );
        let review: AlbumReview = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(review.source, "TiVo");

        let response = call(
            &mut daemon,
            methods::CATALOG_ALBUM_REVIEW,
            json!({"id": ""}),
        );
        assert_eq!(
            response.error.map(|error| error.code),
            Some(error_codes::INVALID_REQUEST.to_owned())
        );
        let response = call(
            &mut daemon,
            methods::CATALOG_ALBUM_REVIEW,
            json!({"id": "9999"}),
        );
        assert_eq!(
            response.error.map(|error| error.code),
            Some(error_codes::NOT_FOUND.to_owned())
        );
    }

    #[test]
    fn serves_bio_and_typed_errors() {
        let mut daemon = FakeDaemon::new();
        let response = call(
            &mut daemon,
            methods::CATALOG_ARTIST_BIO,
            json!({"id": "1001"}),
        );
        let bio: ArtistBio = serde_json::from_value(response.result.unwrap()).unwrap();
        assert_eq!(bio.source, "TiVo");

        let response = call(&mut daemon, methods::CATALOG_ARTIST_BIO, json!({"id": ""}));
        assert_eq!(
            response.error.map(|error| error.code),
            Some(error_codes::INVALID_REQUEST.to_owned())
        );
        let response = call(
            &mut daemon,
            methods::CATALOG_ARTIST_BIO,
            json!({"id": "9999"}),
        );
        assert_eq!(
            response.error.map(|error| error.code),
            Some(error_codes::NOT_FOUND.to_owned())
        );
    }
}
