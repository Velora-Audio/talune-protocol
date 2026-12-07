use serde_json::json;
use talune_protocol::payloads::QueueBlockArtistParams;
use talune_protocol::{content_settings, methods};

#[test]
fn rich_queue_methods_are_on_the_wire() {
    for method in [
        methods::QUEUE_SKIP_OCCURRENCE,
        methods::QUEUE_RESTORE,
        methods::QUEUE_BLOCK_ARTIST,
        methods::QUEUE_UNBLOCK_ARTIST,
    ] {
        assert!(
            methods::ALL.contains(&method),
            "método fora de methods::ALL: {method}"
        );
    }
    assert_eq!(methods::QUEUE_SKIP_OCCURRENCE, "queue.skip_occurrence");
    assert_eq!(methods::QUEUE_RESTORE, "queue.restore");
    assert_eq!(methods::QUEUE_BLOCK_ARTIST, "queue.block_artist");
    assert_eq!(methods::QUEUE_UNBLOCK_ARTIST, "queue.unblock_artist");
}

#[test]
fn block_artist_params_validate() {
    let valid = QueueBlockArtistParams {
        artist_id: "123".to_string(),
        artist_name: Some("Artista".to_string()),
    };
    assert!(valid.is_valid());
    assert!(QueueBlockArtistParams {
        artist_id: "123".to_string(),
        artist_name: None,
    }
    .is_valid());
    for params in [
        QueueBlockArtistParams {
            artist_id: String::new(),
            artist_name: None,
        },
        QueueBlockArtistParams {
            artist_id: "   ".to_string(),
            artist_name: None,
        },
        QueueBlockArtistParams {
            artist_id: "x".repeat(257),
            artist_name: None,
        },
        QueueBlockArtistParams {
            artist_id: "123".to_string(),
            artist_name: Some(String::new()),
        },
    ] {
        assert!(!params.is_valid(), "válido indevido: {params:?}");
    }
}

#[test]
fn block_artist_params_round_trip_from_the_fixture() {
    let text = include_str!("../fixtures/requests/queue.block_artist.json");
    let message: serde_json::Value = serde_json::from_str(text).unwrap();
    let params: QueueBlockArtistParams = serde_json::from_value(message["params"].clone()).unwrap();
    assert!(params.is_valid());
    assert_eq!(params.artist_id, "123");
    assert!(serde_json::from_value::<QueueBlockArtistParams>(json!({})).is_err());
}

#[test]
fn content_settings_keys_are_known() {
    assert!(content_settings::is_key(
        content_settings::KEY_ALLOW_EXPLICIT
    ));
    assert!(content_settings::is_key(
        content_settings::KEY_BLOCKED_ARTISTS
    ));
    assert!(!content_settings::is_key("content.unknown"));
    const _: () = {
        assert!(content_settings::DEFAULT_ALLOW_EXPLICIT);
    };
}

#[test]
fn catalog_shapes_ignore_unknown_isrc_for_forward_compat() {
    // O wire ainda não expõe `isrc` (só no pin convergido); payload futuro
    // com o campo não pode quebrar o parse.
    let item: talune_protocol::payloads::CatalogItem = serde_json::from_value(json!({
        "type": "track",
        "id": "7",
        "title": "Song",
        "isrc": "USQX91300108",
    }))
    .unwrap();
    assert_eq!(item.id, "7");
}
