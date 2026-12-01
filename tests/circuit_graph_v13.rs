use cirnet_contracts_native::{
    circuit_graph::{
        Board, CircuitGraphV13, Contact, LegacyBoard, LegacyCatalogSelection, LegacyComponent,
        LegacyContext, LegacyFrame, LegacyPackage, LegacyParameter, MigrationError,
        MigrationStatus, Package, PhysicalInstance, legacy_native_id, migrate_legacy,
        migrate_legacy_with_context,
    },
    validation::Registry,
};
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
fn historical_versions_preserve_fanout_authored_memory_and_lossless_metadata() {
    let registry = Registry::load(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut prior = None;
    for version in ["1.0", "1.1", "1.2"] {
        let source = format!(
            r#"{{"schema_version":"{version}","circuit_id":"old",
            "modules":[{{"id":"Nguồn / A","type":"HISTORICAL","properties":{{"state":null,
            "memory":{{"version":"1.0","word_bits":8,"depth":2,"data":[1,255]}},
            "precision":90071992547409931234567890}}}},
            {{"id":"B","type":"UNKNOWN"}},{{"id":"C","type":"UNKNOWN"}}],
            "connections":[{{"source":"Nguồn / A.io","destination":"C.io"}},
            {{"source":"Nguồn / A.io","destination":"B.io","metadata":{{"bend":0.01234567890123456789}}}}]}}"#
        );
        let migrated = migrate_legacy(&registry, source.as_bytes()).unwrap();
        assert_eq!(migrated.original, source.as_bytes());
        assert_eq!(migrated.status, MigrationStatus::RequiresContext);
        assert_eq!(migrated.graph.nets[0].terminals.len(), 3);
        assert_eq!(
            migrated.graph.nets[0]
                .directed_edges
                .as_ref()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            migrated.graph.memory.as_ref().unwrap()[0]
                .words
                .as_ref()
                .unwrap(),
            &["1", "ff"]
        );
        let opaque = migrated.graph.instances[2]
            .properties_json
            .as_ref()
            .unwrap();
        assert!(opaque.contains("90071992547409931234567890"));
        assert!(opaque.contains("\"state\":null"));
        if let Some(nets) = &prior {
            assert_eq!(&migrated.graph.nets, nets);
        }
        prior = Some(migrated.graph.nets);
    }
    assert_ne!(
        legacy_native_id("é").unwrap(),
        legacy_native_id("c3a9").unwrap()
    );
    assert!(legacy_native_id(&"a".repeat(63)).is_err());
    assert!(matches!(
        migrate_legacy(&registry, br#"{"schema_version":"1.2"}"#),
        Err(MigrationError::Invalid(_))
    ));
    let frame = LegacyFrame::three_js_board();
    let inches = frame.point_mm([0.13, 0.26, 0.39], true);
    for (actual, expected) in inches.into_iter().zip([2.54, -7.62, 5.08]) {
        assert!((actual - expected).abs() < 1e-10);
    }
    let rotation = frame.rotation_xyzw([0.0, 90.0, 0.0]);
    assert!((rotation[2] - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-10);
}

#[test]
fn exact_context_maps_rigid_and_flexible_mounts_and_parameter_precedence() {
    let registry = Registry::load(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let catalog_digest = "a".repeat(64);
    for flexible in [false, true] {
        let mut mount = json!({
            "kind":"breadboard", "version":1, "boardId":"bench", "partId":"part",
            "partRevision":1, "packageId":"radial", "packageRevision":2,
            "contacts":[{"kind":"pin-contact","version":1,"pinId":"lead1","contactId":"A1"},
                        {"kind":"pin-contact","version":1,"pinId":"lead2","contactId":"A2"}]
        });
        if flexible {
            mount["kind"] = json!("breadboard-flexible");
            mount["mechanicalProfileId"] = json!("bend");
            mount["mechanicalProfileRevision"] = json!(3);
            mount["geometryRevision"] = json!(1);
            mount["bodyPose"] =
                json!({"position":{"x":0.13,"y":0.26,"z":0.13},"rotation":{"x":90,"y":90,"z":0}});
            mount["leads"] = json!([{"pinId":"lead1","controlPoints":[{"x":0,"y":0.13,"z":0}]},
                 {"pinId":"lead2","controlPoints":[]}]);
        } else {
            mount["pose"] = json!({"position":{"x":0.13,"y":0.26,"z":0.13},"rotation":90});
        }
        let mut source = json!({
            "schema_version":if flexible {"1.2"} else {"1.1"}, "circuit_id":"bench",
            "modules":[{"id":"bench","type":"BOARD_ALIAS"},{"id":"component","type":"PART_ALIAS","mount":mount,
            "properties":{"state":true,"resistanceOhms":33,"resistance_ohm":22}}], "connections":[]
        });
        let mut context = LegacyContext {
            frame: Some(LegacyFrame::three_js_board()),
            ..LegacyContext::default()
        };
        context.catalog_selection = Some(LegacyCatalogSelection {
            id: "historic",
            revision: "r1",
            sha256: &catalog_digest,
            historical_default: true,
        });
        context.catalog.insert(
            "BOARD_ALIAS",
            LegacyComponent {
                canonical_type: "board",
                ports: vec![],
                control_properties: Default::default(),
                parameters: vec![],
            },
        );
        context.catalog.insert(
            "PART_ALIAS",
            LegacyComponent {
                canonical_type: "part",
                ports: vec![],
                control_properties: [("state", "power")].into(),
                parameters: vec![LegacyParameter {
                    id: "resistance",
                    unit: "ohm",
                    properties: &["resistanceOhms", "resistance_ohm"],
                }],
            },
        );
        context.boards.insert(
            "bench",
            LegacyBoard {
                definition: Board {
                    instance: "bench".into(),
                    id: "board".into(),
                    revision: "r1".into(),
                    contacts: ["A1", "A2"]
                        .iter()
                        .map(|id| Contact {
                            id: (*id).into(),
                            position_mm: [0.0; 3],
                            node: None,
                        })
                        .collect(),
                    library: None,
                    model: None,
                    insertion: None,
                },
                placement: PhysicalInstance {
                    id: "bench".into(),
                    translation_mm: [0.0; 3],
                    rotation_xyzw: [0.0, 0.0, 0.0, 1.0],
                    scale: [1.0; 3],
                    parent: None,
                    schematic_instance: Some("bench".into()),
                    model: None,
                    package: None,
                    component: None,
                    terminal_ports: None,
                },
            },
        );
        context.packages.insert(
            "component",
            LegacyPackage {
                part_id: "part",
                part_revision: "1",
                package: Package {
                    id: "radial".into(),
                    revision: "2".into(),
                    profile: flexible.then(|| "bend".into()),
                    profile_revision: flexible.then(|| "3".into()),
                    geometry_revision: flexible.then(|| "1".into()),
                    geometry: None,
                    profile_geometry: None,
                },
            },
        );
        let bytes = serde_json::to_vec(&source).unwrap();
        let migrated = migrate_legacy_with_context(&registry, &bytes, &context).unwrap();
        assert_eq!(
            migrated.status,
            MigrationStatus::Complete,
            "{:?}",
            migrated.issues
        );
        assert_eq!(migrated.graph.controls.unwrap()[0].id, "power");
        assert_eq!(
            migrated.graph.instances[1].parameters.as_ref().unwrap()[0].value,
            "33"
        );
        let physical = migrated.graph.physical.unwrap();
        assert_eq!(physical.instances[1].parent.as_deref(), Some("bench"));
        assert_eq!(
            physical.mounts[0].mode,
            if flexible { "flexible" } else { "rigid" }
        );
        for (actual, expected) in physical.instances[1]
            .translation_mm
            .into_iter()
            .zip([2.54, -2.54, 5.08])
        {
            assert!((actual - expected).abs() < 1e-10);
        }
        if flexible {
            assert_eq!(
                physical.mounts[0].leads.as_ref().unwrap()[0]
                    .points_mm
                    .len(),
                1
            );
            let rotation = physical.instances[1].rotation_xyzw;
            for (actual, expected) in rotation.into_iter().zip([0.5, 0.5, 0.5, 0.5]) {
                assert!((actual - expected).abs() < 1e-10);
            }
        }
        source["modules"][1]["mount"]["contacts"][0]["contactId"] = json!("missing");
        let bytes = serde_json::to_vec(&source).unwrap();
        let partial = migrate_legacy_with_context(&registry, &bytes, &context).unwrap();
        assert_eq!(partial.status, MigrationStatus::RequiresContext);
        assert!(
            partial
                .issues
                .iter()
                .any(|issue| issue.code == "MOUNT_CONTEXT_MISMATCH")
        );
        assert_eq!(partial.original, bytes);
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
