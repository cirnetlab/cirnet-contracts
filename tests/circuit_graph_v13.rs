use cirnet_contracts_native::{circuit_graph::CircuitGraphV13, validation::Registry};
use serde_json::json;
use std::path::Path;

#[test]
fn canonical_graph_checks_references_and_keeps_exact_values() {
    let graph = json!({
        "schema_version": "1.3",
        "circuit_id": "main",
        "provenance": {"kind":"legacy","source_version":"1.2","source_sha256":"a".repeat(64)},
        "instances": [
            {"id":"part","component":{"type_id":"custom"},"ports":[{"id":"io"}],
             "parameters":[{"id":"value","value":"9007199254740993.00000000001","unit":"ohm"}]}
        ],
        "nets": [{"id":"net","terminals":[{"instance":"part","port":"io"}]}]
    });
    let registry = Registry::load(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    assert!(
        registry
            .validate("CircuitGraphV13", "structural", &graph)
            .is_ok()
    );
    let canonical = CircuitGraphV13::from_value(graph.clone()).unwrap();
    assert_eq!(
        canonical,
        CircuitGraphV13::parse(&canonical.to_bytes().unwrap()).unwrap()
    );
    let mut invalid = graph;
    invalid["nets"][0]["terminals"][0]["port"] = json!("unknown");
    assert!(CircuitGraphV13::from_value(invalid.clone()).is_err());
    assert!(
        registry
            .validate("CircuitGraphV13", "structural", &invalid)
            .is_err()
    );
}

#[test]
fn physical_links_bind_exact_assembly_ports_and_board_contacts() {
    let graph = json!({
        "schema_version":"1.3", "circuit_id":"wired-bench",
        "provenance":{"kind":"legacy","source_version":"1.2","source_sha256":"a".repeat(64)},
        "instances":[{"id":"supply","component":{"type_id":"DC_SUPPLY"},"ports":[{"id":"PLUS"}]}],
        "nets":[],
        "physical":{
            "instances":[
                {"id":"bench","translation_mm":[0,0,0],"rotation_xyzw":[0,0,0,1],"scale":[1,1,1]},
                {"id":"placed-supply","schematic_instance":"supply","translation_mm":[20,0,0],
                 "rotation_xyzw":[0,0,0,1],"scale":[1,1,1],
                 "terminal_ports":[{"terminal":"red-socket","port":"PLUS"}]}
            ],
            "boards":[{"instance":"bench","id":"contact-board","revision":"r1",
                       "contacts":[{"id":"A1","position_mm":[0.125,0,0]}]}],
            "mounts":[],
            "links":[{"id":"power-wire",
                "start":{"kind":"port","instance":"placed-supply","port":"PLUS"},
                "end":{"kind":"contact","board":"bench","contact":"A1"}
            }]
        }
    });
    let registry = Registry::load(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let canonical = CircuitGraphV13::from_value(graph.clone()).unwrap();
    assert_eq!(
        CircuitGraphV13::parse(&canonical.to_bytes().unwrap()).unwrap(),
        canonical
    );
    assert!(
        registry
            .validate("CircuitGraphV13", "structural", &graph)
            .is_ok()
    );
    let mut incoming = graph.clone();
    incoming["physical"]["links"][0]["start"]["instance"] = json!("supply");
    let mut wrong_contact = graph.clone();
    wrong_contact["physical"]["links"][0]["end"]["contact"] = json!("A2");
    let mut duplicate = graph.clone();
    let original = &graph["physical"]["links"][0];
    duplicate["physical"]["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id":"other-id", "start":original["end"], "end":original["start"],
        }));
    for invalid in [incoming, wrong_contact, duplicate] {
        let error = CircuitGraphV13::from_value(invalid.clone()).unwrap_err();
        assert_eq!(error.path, "/physical/links");
        assert!(
            registry
                .validate("CircuitGraphV13", "structural", &invalid)
                .is_err()
        );
    }
    let mut unmatched_pin = graph;
    unmatched_pin["physical"]["instances"][1]["terminal_ports"][0]["port"] = json!("wrong-port");
    let error = CircuitGraphV13::from_value(unmatched_pin).unwrap_err();
    assert_eq!(error.path, "/physical/instances/terminal_ports");
}

#[test]
fn canonical_fanout_memory_and_opaque_metadata_round_trip_without_precision_loss() {
    let provenance = json!({
        "kind": "native",
        "project_id": "project",
        "schematic_id": "design",
        "manifest_sha256": "a".repeat(64),
        "resources": [
            {"id": "design", "kind": "schematic", "sha256": "b".repeat(64)},
            {"id": "library", "kind": "library", "sha256": "c".repeat(64)}
        ]
    });
    let properties = r#"{"precision":90071992547409931234567890,"state":null}"#;
    let edge_metadata = r#"{"bend":0.01234567890123456789}"#;
    let component = json!({
        "component_id": "buffer", "revision": "r1", "variant": "logical",
        "library": {"id": "library", "version": "1", "sha256": "c".repeat(64)}
    });
    let terminal = |id: &str| json!({"instance": id, "port": "io"});
    let graph = json!({
        "schema_version": "1.3", "circuit_id": "memory", "provenance": provenance,
        "instances": [
            {"id": "source", "component": component, "ports": [{"id": "io"}], "properties_json": properties},
            {"id": "out-a", "component": component, "ports": [{"id": "io"}]},
            {"id": "out-b", "component": component, "ports": [{"id": "io"}]}
        ],
        "nets": [{
            "id": "fanout",
            "terminals": [terminal("source"), terminal("out-a"), terminal("out-b")],
            "directed_edges": [
                {"source": terminal("source"), "destination": terminal("out-a")},
                {"source": terminal("source"), "destination": terminal("out-b"), "metadata_json": edge_metadata}
            ]
        }],
        "memory": [{"instance": "source", "slot": "data", "word_bits": 8, "depth": 2, "words": ["1", "ff"]}]
    });
    let parsed = CircuitGraphV13::from_value(graph.clone()).unwrap();
    let output = serde_json::from_slice::<serde_json::Value>(&parsed.to_bytes().unwrap()).unwrap();
    assert_eq!(output, graph);
    assert_eq!(parsed.nets[0].terminals.len(), 3);
    let mut invalid = graph;
    invalid["memory"][0]["words"][1] = json!("100");
    assert_eq!(
        CircuitGraphV13::from_value(invalid).unwrap_err().path,
        "/memory/words"
    );
}

#[test]
fn canonical_exchange_rejects_previous_graph_shapes() {
    for version in ["1.0", "1.1", "1.2"] {
        let graph = json!({"schema_version": version, "circuit_id": "old", "modules": [], "connections": []});
        assert!(CircuitGraphV13::from_value(graph).is_err(), "{version}");
    }
}

#[test]
fn canonical_reader_rejects_duplicate_keys_and_out_of_range_exact_values() {
    assert!(CircuitGraphV13::parse(br#"{"schema_version":"1.2","schema_version":"1.3",
        "circuit_id":"duplicate","instances":[],"nets":[],
        "provenance":{"kind":"legacy","source_version":"1.2","source_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}}"#).is_err());
    let graph = json!({
        "schema_version":"1.3","circuit_id":"bounds","instances":[],"nets":[],
        "provenance":{"kind":"legacy","source_version":"1.2","source_sha256":"a".repeat(64)},
        "sheets":[{"id":"root","name":"Main"}],
        "connection_points":[{"id":"point","sheet":"root","position_nm":["9223372036854775808","0"],"kind":"open"}]
    });
    assert!(CircuitGraphV13::from_value(graph).is_err());
}
