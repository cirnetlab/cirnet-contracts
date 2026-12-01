use super::*;
use crate::validation::Registry;
use serde::Serialize;
use sha2::{Digest as _, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MigrationStatus {
    Complete,
    Preserved,
    RequiresContext,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct MigrationIssue {
    pub code: &'static str,
    pub path: String,
    pub message: &'static str,
}

#[derive(Debug)]
pub enum MigrationError {
    Invalid(GraphError),
    UnsupportedVersion(String),
    Ambiguous(GraphError),
}

impl fmt::Display for MigrationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(error) => write!(formatter, "invalid legacy source {error}"),
            Self::UnsupportedVersion(version) => {
                write!(formatter, "unsupported legacy version {version}")
            }
            Self::Ambiguous(error) => write!(formatter, "ambiguous legacy source {error}"),
        }
    }
}
impl std::error::Error for MigrationError {}

#[derive(Debug)]
pub struct LegacyMigration<'a> {
    pub graph: CircuitGraphV13,
    pub status: MigrationStatus,
    pub issues: Vec<MigrationIssue>,
    /// Exact caller-owned source bytes, even when the graph also retains opaque fields.
    pub original: &'a [u8],
}

#[derive(Default)]
pub struct LegacyContext<'a> {
    /// Caller-selected, revision-specific catalog keyed by the exact legacy alias.
    pub catalog: BTreeMap<&'a str, LegacyComponent<'a>>,
    pub catalog_selection: Option<LegacyCatalogSelection<'a>>,
    /// Coordinate convention explicitly selected for the supplied historical document.
    pub frame: Option<LegacyFrame>,
    /// Verified board definitions and placed board transforms keyed by source module ID.
    pub boards: BTreeMap<&'a str, LegacyBoard>,
    /// Caller-resolved physical revisions keyed by source module ID.
    pub packages: BTreeMap<&'a str, LegacyPackage<'a>>,
}

#[derive(Serialize)]
pub struct LegacyCatalogSelection<'a> {
    pub id: &'a str,
    pub revision: &'a str,
    pub sha256: &'a str,
    pub historical_default: bool,
}

pub struct LegacyComponent<'a> {
    pub canonical_type: &'a str,
    pub ports: Vec<Port>,
    /// Exact authored properties declared persistent by the selected catalog.
    pub control_properties: BTreeMap<&'a str, &'a str>,
    /// Canonical field names precede historical aliases in the ordered property list.
    pub parameters: Vec<LegacyParameter<'a>>,
}

pub struct LegacyParameter<'a> {
    pub id: &'a str,
    pub unit: &'a str,
    pub properties: &'a [&'a str],
}

pub struct LegacyBoard {
    pub definition: Board,
    pub placement: PhysicalInstance,
}

pub struct LegacyPackage<'a> {
    pub part_id: &'a str,
    pub part_revision: &'a str,
    pub package: Package,
}

/// The right-handed conversion maps Three.js `[x,y,z]` to native `[x,-z,y]`.
#[derive(Clone, Copy, Debug)]
pub struct LegacyFrame {
    pub millimetres_per_world_unit: f64,
    pub origin_mm: [f64; 3],
}

impl LegacyFrame {
    /// Use only for sources authored with the historical 0.13 units per board pitch.
    pub fn three_js_board() -> Self {
        Self {
            millimetres_per_world_unit: 2.54 / 0.13,
            origin_mm: [0.0; 3],
        }
    }

    pub fn point_mm(self, [x, y, z]: [f64; 3], board_local: bool) -> [f64; 3] {
        let origin = if board_local {
            [0.0; 3]
        } else {
            self.origin_mm
        };
        std::array::from_fn(|axis| {
            [x, -z, y][axis] * self.millimetres_per_world_unit + origin[axis]
        })
    }

    /// Convert historical Euler degrees with YXZ composition to native XYZW.
    pub fn rotation_xyzw(self, [x, y, z]: [f64; 3]) -> [f64; 4] {
        let [sx, sy, sz] = [x, y, z].map(|angle| (angle.to_radians() * 0.5).sin());
        let [cx, cy, cz] = [x, y, z].map(|angle| (angle.to_radians() * 0.5).cos());
        let qx = sx * cy * cz + cx * sy * sz;
        let qy = cx * sy * cz - sx * cy * sz;
        let qz = cx * cy * sz - sx * sy * cz;
        let qw = cx * cy * cz + sx * sy * sz;
        [qx, -qz, qy, qw]
    }
}

/// Encode every UTF-8 byte to keep the portable native ID mapping injective.
/// A long legacy ID requires an explicit caller-provided native identity map.
pub fn legacy_native_id(id: &str) -> Result<String, GraphError> {
    if id.is_empty() || id.len() > 62 {
        return Err(GraphError::new(
            "",
            "source identity needs an explicit native identity mapping",
        ));
    }
    use fmt::Write;
    let mut result = String::with_capacity(3 + id.len() * 2);
    result.push_str("cg-");
    for byte in id.bytes() {
        write!(&mut result, "{byte:02x}").expect("write to string");
    }
    Ok(result)
}

pub fn migrate_legacy<'a>(
    registry: &Registry,
    bytes: &'a [u8],
) -> Result<LegacyMigration<'a>, MigrationError> {
    migrate_legacy_with_context(registry, bytes, &LegacyContext::default())
}

/// Validate the selected historical wire profile before deriving canonical connectivity.
pub fn migrate_legacy_with_context<'a>(
    registry: &Registry,
    bytes: &'a [u8],
    context: &LegacyContext<'_>,
) -> Result<LegacyMigration<'a>, MigrationError> {
    check_bytes(bytes.len()).map_err(MigrationError::Invalid)?;
    let source = wire_json::parse(bytes).map_err(|error| invalid("", error.to_string()))?;
    let version = source["schema_version"]
        .as_str()
        .ok_or_else(|| invalid("/schema_version", "version required"))?;
    let profile = match version {
        "1.0" | "1.1" => "CircuitGraph",
        "1.2" => "CircuitGraphV12",
        version => return Err(MigrationError::UnsupportedVersion(version.into())),
    };
    registry
        .check_contract(profile, "structural", &source)
        .map_err(|error| invalid("", error.to_string()))?;
    let modules = source["modules"].as_array().expect("validated modules");
    let connections = source["connections"]
        .as_array()
        .expect("validated connections");
    if modules.len() > 20000 || connections.len() > 100000 {
        return Err(invalid("", "legacy graph exceeds canonical record limits"));
    }
    let index = module_index(modules)?;
    if !context.catalog.is_empty()
        && !context.catalog_selection.as_ref().is_some_and(|catalog| {
            !catalog.id.is_empty()
                && !catalog.revision.is_empty()
                && catalog.sha256.len() == 64
                && catalog
                    .sha256
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        })
    {
        return Err(invalid(
            "/catalog",
            "provide the exact selected catalog revision and SHA-256",
        ));
    }
    let mut endpoints = BTreeMap::new();
    let mut edges = Vec::with_capacity(connections.len());
    let mut physical_connections = Vec::new();
    let mut issues = Vec::new();
    for (number, edge) in connections.iter().enumerate() {
        let terminal = |field: &str| {
            let path = format!("/connections/{number}/{field}");
            let value = edge[field].as_str().expect("validated endpoint");
            let (instance, port) = value.split_once('.').expect("validated endpoint syntax");
            if !index.contains_key(instance) {
                return Err(MigrationError::Ambiguous(GraphError::new(
                    path,
                    "unresolved endpoint instance",
                )));
            }
            Ok(Terminal {
                instance: instance.into(),
                port: port.into(),
            })
        };
        let source = terminal("source")?;
        let destination = terminal("destination")?;
        if [source.port.as_str(), destination.port.as_str()]
            .iter()
            .any(|port| port.starts_with("contact:"))
        {
            physical_connections.push(edge.clone());
            issue(
                &mut issues,
                "PHYSICAL_CONNECTION_PRESERVED",
                format!("/connections/{number}"),
                "a contact-specific connection needs a separate physical and logical mapping",
            );
            continue;
        }
        let mut intern = |terminal: &Terminal| {
            let next = endpoints.len();
            *endpoints.entry(terminal.clone()).or_insert(next)
        };
        let start = intern(&source);
        let end = intern(&destination);
        edges.push((
            start,
            end,
            DirectedEdge {
                source,
                destination,
                metadata_json: edge.get("metadata").cloned().map(encode_opaque_json),
            },
        ));
    }
    let mut graph = CircuitGraphV13 {
        schema_version: "1.3".into(),
        circuit_id: source["circuit_id"]
            .as_str()
            .expect("validated circuit ID")
            .into(),
        provenance: Provenance::Legacy {
            source_version: version.into(),
            source_sha256: format!("{:x}", Sha256::digest(bytes)),
        },
        instances: Vec::with_capacity(modules.len()),
        nets: group_nets(&endpoints, edges),
        sheets: None,
        buses: None,
        connection_points: None,
        memory: None,
        inputs: None,
        controls: None,
        physical: None,
        presentation_json: if context.catalog_selection.is_some()
            || !physical_connections.is_empty()
        {
            Some(encode_opaque_json(serde_json::json!({
                "legacy_catalog": context.catalog_selection,
                "legacy_physical_connections": physical_connections,
            })))
        } else {
            None
        },
        extensions_json: source.get("metadata").cloned().map(encode_opaque_json),
    };
    let mut memory = Vec::new();
    let mut settings = Vec::new();
    let mut physical = Physical {
        instances: vec![],
        boards: vec![],
        mounts: vec![],
        jumpers: None,
        links: None,
    };
    let mut added_boards = BTreeSet::new();
    for (&id, &module) in &index {
        let catalog = context
            .catalog
            .get(module["type"].as_str().expect("validated module type"));
        if catalog.is_none() {
            issue(
                &mut issues,
                "CATALOG_REQUIRED",
                format!("/modules/{id}/type"),
                "resolve component aliases, ports and historical defaults against the selected catalog",
            );
        }
        let terminals = endpoints
            .range(
                Terminal {
                    instance: id.into(),
                    port: String::new(),
                }..,
            )
            .take_while(|(terminal, _)| terminal.instance == id)
            .map(|(terminal, _)| terminal.port.as_str());
        let mut ports: BTreeMap<_, _> = catalog
            .into_iter()
            .flat_map(|entry| &entry.ports)
            .map(|port| (port.id.clone(), port.clone()))
            .collect();
        for pin in terminals {
            if catalog.is_some() && !ports.contains_key(pin) {
                issue(
                    &mut issues,
                    "PORT_UNRESOLVED",
                    format!("/modules/{id}/ports/{pin}"),
                    "endpoint does not match a port in the selected catalog",
                );
            }
            ports.entry(pin.into()).or_insert_with(|| Port {
                id: pin.into(),
                direction: None,
                domain: None,
                width: None,
            });
        }
        if module["signal_domains"]["version"] == "1.0"
            && let Some(domains) = module["signal_domains"]["ports"].as_object()
        {
            for (name, domain) in domains {
                let domain = domain
                    .as_str()
                    .expect("validated signal domain")
                    .to_ascii_lowercase();
                let port = ports.entry(name.clone()).or_insert_with(|| Port {
                    id: name.clone(),
                    direction: None,
                    domain: None,
                    width: None,
                });
                if port
                    .domain
                    .as_ref()
                    .is_some_and(|selected| selected != &domain)
                {
                    issue(
                        &mut issues,
                        "DOMAIN_PRESERVED",
                        format!("/modules/{id}/signal_domains"),
                        "authored domain conflicts with the selected catalog and survives as metadata",
                    );
                } else {
                    port.domain = Some(domain);
                }
            }
        }
        let mut properties = module.as_object().expect("validated module").clone();
        properties.shift_remove("id");
        if catalog.is_none_or(|catalog| module["type"] == catalog.canonical_type) {
            properties.shift_remove("type");
        }
        let authored = &module["properties"];
        if let Some(image) = authored.get("memory") {
            if let Some(mapped) = memory_image(registry, id, image) {
                memory.push(mapped);
            } else {
                issue(
                    &mut issues,
                    "MEMORY_PRESERVED",
                    format!("/modules/{id}/properties/memory"),
                    "unsupported memory definition retained as authored JSON",
                );
            }
        }
        preserve_controls(id, authored, catalog, &mut settings, &mut issues);
        let parameters = catalog
            .map(|catalog| {
                catalog.parameters.iter().filter_map(|rule| {
                let raw = rule.properties.iter().find_map(|name| authored.get(*name))?;
                if let Some(number) = raw.as_number() {
                    Some(Parameter {
                        id: rule.id.into(), value: number.to_string(), unit: rule.unit.into(),
                        tolerance_ppm: None,
                    })
                } else {
                    issue(&mut issues, "PARAMETER_PRESERVED", format!("/modules/{id}/properties"),
                        "selected parameter value is outside the numeric conversion profile");
                    None
                }
            }).collect::<Vec<_>>()
            })
            .filter(|rows| !rows.is_empty());
        project_placement(
            id,
            module,
            context,
            &index,
            &mut physical,
            &mut added_boards,
            &mut issues,
        )?;
        graph.instances.push(Instance {
            id: id.into(),
            component: ComponentIdentity {
                type_id: Some(
                    catalog
                        .map_or(module["type"].as_str().expect("validated type"), |entry| {
                            entry.canonical_type
                        })
                        .into(),
                ),
                library: None,
                component_id: None,
                revision: None,
                variant: None,
            },
            ports: ports.into_values().collect(),
            placements: None,
            parameters,
            properties_json: (!properties.is_empty())
                .then(|| encode_opaque_json(Value::Object(properties))),
        });
    }
    if !memory.is_empty() {
        graph.memory = Some(memory);
    }
    if !settings.is_empty() {
        settings.sort_by(|a, b| (&a.instance, &a.id).cmp(&(&b.instance, &b.id)));
        graph.controls = Some(settings);
    }
    if !physical.instances.is_empty() {
        graph.physical = Some(physical);
    }
    graph.validate().map_err(MigrationError::Ambiguous)?;
    let status = if issues
        .iter()
        .any(|issue| !issue.code.ends_with("_PRESERVED"))
    {
        MigrationStatus::RequiresContext
    } else if !issues.is_empty() {
        MigrationStatus::Preserved
    } else {
        MigrationStatus::Complete
    };
    Ok(LegacyMigration {
        graph,
        status,
        issues,
        original: bytes,
    })
}

fn module_index(modules: &[Value]) -> Result<BTreeMap<&str, &Value>, MigrationError> {
    let mut index = BTreeMap::new();
    for (position, module) in modules.iter().enumerate() {
        let id = module["id"].as_str().expect("validated ID");
        if index.insert(id, module).is_some() {
            return Err(MigrationError::Ambiguous(GraphError::new(
                format!("/modules/{position}/id"),
                "duplicate module identity",
            )));
        }
    }
    Ok(index)
}

fn invalid(path: &str, message: impl Into<String>) -> MigrationError {
    MigrationError::Invalid(GraphError::new(path, message))
}

fn issue(
    issues: &mut Vec<MigrationIssue>,
    code: &'static str,
    path: String,
    message: &'static str,
) {
    issues.push(MigrationIssue {
        code,
        path,
        message,
    });
}

fn group_nets(
    endpoints: &BTreeMap<Terminal, usize>,
    edges: Vec<(usize, usize, DirectedEdge)>,
) -> Vec<Net> {
    let mut parents: Vec<_> = (0..endpoints.len()).collect();
    let mut size = vec![1; endpoints.len()];
    for (a, b, _) in &edges {
        let (mut a, mut b) = (find(&mut parents, *a), find(&mut parents, *b));
        if a == b {
            continue;
        }
        if size[a] < size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        parents[b] = a;
        size[a] += size[b];
    }
    let mut groups = HashMap::new();
    let mut nets = Vec::new();
    for (terminal, id) in endpoints {
        let root = find(&mut parents, *id);
        let next = nets.len();
        let index = *groups.entry(root).or_insert_with(|| {
            nets.push(Net {
                id: format!("legacy-net-{}", next + 1),
                terminals: vec![],
                name: None,
                domain: None,
                points: None,
                directed_edges: Some(vec![]),
            });
            next
        });
        nets[index].terminals.push(terminal.clone());
    }
    for (id, _, edge) in edges {
        let net = groups[&find(&mut parents, id)];
        nets[net]
            .directed_edges
            .as_mut()
            .expect("migration edges")
            .push(edge);
    }
    for net in &mut nets {
        net.directed_edges
            .as_mut()
            .expect("migration edges")
            .sort_by(|a, b| {
                (&a.source, &a.destination, &a.metadata_json).cmp(&(
                    &b.source,
                    &b.destination,
                    &b.metadata_json,
                ))
            });
    }
    nets
}

fn find(parents: &mut [usize], mut id: usize) -> usize {
    while parents[id] != id {
        parents[id] = parents[parents[id]];
        id = parents[id];
    }
    id
}

fn memory_image(registry: &Registry, id: &str, image: &Value) -> Option<Memory> {
    registry
        .check_contract("MemoryImage", "structural", image)
        .ok()?;
    Some(Memory {
        instance: id.into(),
        slot: "legacy-memory".into(),
        word_bits: 8,
        depth: image["depth"].as_u64()?.try_into().ok()?,
        words: Some(
            image["data"]
                .as_array()?
                .iter()
                .map(|word| word.as_u64().map(|number| format!("{number:x}")))
                .collect::<Option<_>>()?,
        ),
        asset: None,
    })
}

fn preserve_controls(
    id: &str,
    authored: &Value,
    catalog: Option<&LegacyComponent<'_>>,
    settings: &mut Vec<Setting>,
    issues: &mut Vec<MigrationIssue>,
) {
    let Some(properties) = authored.as_object() else {
        return;
    };
    for (name, value) in properties {
        if let Some(control) =
            catalog.and_then(|catalog| catalog.control_properties.get(name.as_str()))
        {
            if let Some(word) = value.as_bool().map(u64::from).or_else(|| value.as_u64()) {
                settings.push(Setting {
                    instance: id.into(),
                    id: (*control).into(),
                    value: format!("{word:x}"),
                });
            } else {
                issue(
                    issues,
                    "CONTROL_PRESERVED",
                    format!("/modules/{id}/properties/{name}"),
                    "selected persistent control requires an unsigned integer or boolean",
                );
            }
        } else if matches!(name.as_str(), "state" | "value") {
            issue(
                issues,
                "CONTROL_PRESERVED",
                format!("/modules/{id}/properties/{name}"),
                "retained without inferring whether the value is persistent or transient",
            );
        }
    }
}

fn project_placement(
    id: &str,
    module: &Value,
    context: &LegacyContext<'_>,
    modules: &BTreeMap<&str, &Value>,
    physical: &mut Physical,
    added_boards: &mut BTreeSet<String>,
    issues: &mut Vec<MigrationIssue>,
) -> Result<(), MigrationError> {
    if let Some(board) = context.boards.get(id) {
        add_board(id, board, physical, added_boards);
        return Ok(());
    }
    let mount = module.get("mount");
    if mount.is_none() && module.get("position").is_none() && module.get("rotation").is_none() {
        if module.get("physicalDescriptor").is_some() {
            issue(
                issues,
                "DESCRIPTOR_PRESERVED",
                format!("/modules/{id}/physicalDescriptor"),
                "descriptor retained without an authored placement",
            );
        }
        return Ok(());
    }
    let Some(frame) = context.frame else {
        issue(
            issues,
            "FRAME_REQUIRED",
            format!("/modules/{id}"),
            "select the source coordinate basis, scale and origin",
        );
        return Ok(());
    };
    if !frame.millimetres_per_world_unit.is_finite()
        || frame.millimetres_per_world_unit <= 0.0
        || frame.origin_mm.iter().any(|v| !v.is_finite())
    {
        return Err(invalid("", "invalid caller-provided legacy frame"));
    }
    let mut parent = None;
    let mut package = None;
    let mut selected_mount = None;
    let mut selected_board = None;
    let mut pose = module;
    let mut flexible = false;
    if let Some(mount) = mount {
        let board_id = mount["boardId"].as_str().expect("validated mount");
        if !modules.contains_key(board_id) {
            issue(
                issues,
                "MOUNT_BOARD_UNRESOLVED",
                format!("/modules/{id}/mount/boardId"),
                "the selected source does not contain the mounted board instance",
            );
            return Ok(());
        }
        let Some((board, resolved)) = context.boards.get(board_id).zip(context.packages.get(id))
        else {
            issue(
                issues,
                "MOUNT_CONTEXT_REQUIRED",
                format!("/modules/{id}/mount"),
                "supply exact board/contact and part/package/profile definitions",
            );
            return Ok(());
        };
        let bindings: Vec<_> = mount["contacts"]
            .as_array()
            .expect("validated contacts")
            .iter()
            .map(|row| ContactBinding {
                terminal: row["pinId"].as_str().expect("validated pin").into(),
                contact: row["contactId"].as_str().expect("validated contact").into(),
            })
            .collect();
        let known_contacts: BTreeSet<_> = board
            .definition
            .contacts
            .iter()
            .map(|row| row.id.as_str())
            .collect();
        if bindings
            .iter()
            .any(|row| !known_contacts.contains(row.contact.as_str()))
            || !package_matches(mount, resolved)
        {
            issue(
                issues,
                "MOUNT_CONTEXT_MISMATCH",
                format!("/modules/{id}/mount"),
                "contact or physical revision differs from the selected source",
            );
            return Ok(());
        }
        selected_board = Some((board_id, board));
        flexible = mount["kind"] == "breadboard-flexible";
        pose = if flexible {
            &mount["bodyPose"]
        } else {
            &mount["pose"]
        };
        let leads = mount["leads"].as_array().map(|rows| {
            rows.iter()
                .map(|row| Lead {
                    terminal: row["pinId"].as_str().expect("validated pin").into(),
                    points_mm: row["controlPoints"]
                        .as_array()
                        .expect("validated lead")
                        .iter()
                        .map(|value| frame.point_mm(position(value), true))
                        .collect(),
                })
                .collect()
        });
        parent = Some(board.definition.instance.clone());
        package = Some(resolved.package.clone());
        selected_mount = Some(Mount {
            instance: id.into(),
            board: board.definition.instance.clone(),
            mode: if flexible { "flexible" } else { "rigid" }.into(),
            contacts: bindings,
            leads,
            routing_template: mount["routing"]["template"].as_str().map(str::to_owned),
        });
    } else if let Some(descriptor) = module.get("physicalDescriptor") {
        package = context
            .packages
            .get(id)
            .filter(|resolved| package_matches(descriptor, resolved))
            .map(|resolved| resolved.package.clone());
        if package.is_none() {
            issue(
                issues,
                "DESCRIPTOR_REQUIRED",
                format!("/modules/{id}/physicalDescriptor"),
                "supply the selected exact physical descriptor",
            );
        }
    }
    let relative = parent.is_some();
    let rotation = if flexible {
        position(&pose["rotation"])
    } else {
        [
            0.0,
            pose.get("rotation")
                .map_or(0.0, |value| value.as_f64().unwrap_or(f64::NAN)),
            0.0,
        ]
    };
    let translation_mm = frame.point_mm(position(&pose["position"]), relative);
    let rotation_xyzw = frame.rotation_xyzw(rotation);
    let finite_leads = selected_mount
        .iter()
        .flat_map(|mount| mount.leads.iter().flatten())
        .flat_map(|lead| lead.points_mm.iter().flatten())
        .all(|value| value.is_finite());
    if !(finite_leads
        && translation_mm
            .iter()
            .chain(&rotation_xyzw)
            .all(|value| value.is_finite()))
    {
        issue(
            issues,
            "GEOMETRY_PRESERVED",
            format!("/modules/{id}"),
            "projected coordinates exceed finite binary64",
        );
        return Ok(());
    }
    if let Some((board_id, board)) = selected_board {
        add_board(board_id, board, physical, added_boards);
    }
    physical.instances.push(PhysicalInstance {
        id: id.into(),
        schematic_instance: Some(id.into()),
        parent,
        package,
        translation_mm,
        rotation_xyzw,
        scale: [1.0; 3],
        model: None,
        component: None,
        terminal_ports: None,
    });
    if let Some(mount) = selected_mount {
        physical.mounts.push(mount);
    }
    Ok(())
}

fn add_board(id: &str, board: &LegacyBoard, physical: &mut Physical, added: &mut BTreeSet<String>) {
    if added.insert(id.into()) {
        physical.instances.push(board.placement.clone());
        physical.boards.push(board.definition.clone());
    }
}

fn position(value: &Value) -> [f64; 3] {
    ["x", "y", "z"].map(|axis| match value.get(axis) {
        Some(present) => present.as_f64().unwrap_or(f64::NAN),
        None => 0.0,
    })
}

fn package_matches(value: &Value, resolved: &LegacyPackage<'_>) -> bool {
    fn number_matches(value: &Value, expected: &str) -> bool {
        value
            .as_number()
            .is_some_and(|number| number.as_str() == expected)
    }
    value["partId"] == resolved.part_id
        && number_matches(&value["partRevision"], resolved.part_revision)
        && value["packageId"] == resolved.package.id
        && number_matches(&value["packageRevision"], &resolved.package.revision)
        && resolved.package.profile.as_deref() == value["mechanicalProfileId"].as_str()
        && resolved.package.profile_revision.as_deref()
            == value["mechanicalProfileRevision"]
                .as_number()
                .map(serde_json::Number::as_str)
        && resolved.package.geometry_revision.as_deref()
            == value["geometryRevision"]
                .as_number()
                .map(serde_json::Number::as_str)
}
