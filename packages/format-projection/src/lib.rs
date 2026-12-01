//! Portable adapter for bounded, revision-locked Format Core data.
#![forbid(unsafe_code)]

use cirnet_contracts_native::circuit_graph::*;
use cirnet_format_project::{
    Digest, DocumentEntry, Limits, Manifest, Relationship, Resource, ResourceGraph, ResourceOwner,
    engineering as native,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet, HashMap};

mod import;
pub use import::*;

/// Format Core stores this versioned Contracts extension in authored assembly properties.
pub const ASSEMBLY_PHYSICAL_LINKS_EXTENSION: &str = "cirnet.physical-links.v1";

/// Owned elsewhere by the caller. Engineering documents require exact bytes.
/// Asset and other dependency digests may be supplied by a coherent reader.
#[derive(Clone, Copy)]
pub struct ProjectionResource<'a> {
    pub id: &'a str,
    pub revision: &'a Digest,
    pub document: Option<&'a [u8]>,
}

/// Coherent selection from a project owner. The owner attests the manifest
/// token and streamed resource digests. Document tokens are independently checked.
pub struct ProjectionInput<'a> {
    pub manifest: &'a Manifest,
    pub manifest_revision: &'a Digest,
    pub circuit_id: &'a str,
    pub schematic: &'a str,
    pub assembly: Option<&'a str>,
    pub resources: &'a [ProjectionResource<'a>],
    pub limits: &'a Limits,
}

#[derive(Debug)]
pub struct ProjectedGraph {
    pub graph: CircuitGraphV13,
    pub issues: Vec<ProjectionIssue>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ProjectionIssue {
    pub code: &'static str,
    pub path: String,
    pub message: &'static str,
}

/// Produce a canonical exchange graph from a single validated project selection.
pub fn project(input: ProjectionInput<'_>) -> Result<ProjectedGraph, GraphError> {
    let (documents, graph) = verify(&input)?;
    let schematic = documents
        .get(input.schematic)
        .ok_or_else(|| missing(input.schematic))?;
    let (drawing, authored) = match &schematic.0 {
        native::EngineeringDocument::Schematic(value) => (value, None),
        native::EngineeringDocument::AuthoredSchematic(value) => (&value.schematic, Some(value)),
        _ => {
            return Err(GraphError::new(
                "/schematic",
                "selection must name a schematic",
            ));
        }
    };
    let catalog = Catalog::new(&documents);
    let mut issues = Vec::new();
    for diagnostic in drawing.diagnostics().map_err(format_error)? {
        use native::SchematicDiagnostic::*;
        let (code, id) = match diagnostic {
            UnconnectedPin(id) => ("UNCONNECTED_PIN", id),
            UnboundChildPort(id) => ("UNBOUND_SHEET_PORT", id),
            OpenEndpoint(id) => ("OPEN_ENDPOINT", id),
        };
        issues.push(ProjectionIssue {
            code,
            path: format!("/connection_points/{id}"),
            message: "native schematic records an incomplete endpoint",
        });
    }
    let physical = input
        .assembly
        .map(|id| {
            let doc = documents.get(id).ok_or_else(|| missing(id))?;
            physical(&doc.0, &catalog, input.schematic, &mut issues)
        })
        .transpose()?;
    let mut resources = Vec::with_capacity(input.resources.len());
    for observation in input.resources {
        let (kind, schema_version) = match graph
            .get(observation.id)
            .ok_or_else(|| missing(observation.id))?
        {
            Resource::Document(entry) => (entry.kind.clone(), Some(entry.schema_version.clone())),
            Resource::Asset(_) => ("asset".into(), None),
            Resource::ExternalLibrary(_) => return Err(missing(observation.id)),
        };
        resources.push(ResourceRevision {
            id: observation.id.to_owned(),
            kind,
            schema_version,
            sha256: observation.revision.to_string(),
        });
    }
    resources.sort_by(|a, b| a.id.cmp(&b.id));
    let mut extensions = serde_json::Map::new();
    for (id, (_, metadata)) in &documents {
        if !metadata.is_empty() {
            extensions.insert((*id).into(), json!(metadata));
        }
    }
    let graph = CircuitGraphV13 {
        schema_version: "1.3".into(),
        circuit_id: input.circuit_id.into(),
        provenance: Provenance::Native {
            project_id: input.manifest.project_id.clone(),
            manifest_sha256: input.manifest_revision.to_string(),
            schematic_id: input.schematic.into(),
            assembly_id: input.assembly.map(str::to_owned),
            resources,
        },
        instances: logical_instances(drawing, &catalog)?,
        nets: nets(drawing, authored)?,
        sheets: Some(
            drawing
                .sheets
                .iter()
                .map(|sheet| Sheet {
                    id: id(&sheet.id),
                    name: sheet.name.clone(),
                    parent: sheet.parent.as_ref().map(id),
                })
                .collect(),
        ),
        buses: drawing.buses.as_ref().map(|buses| {
            buses
                .iter()
                .map(|bus| Bus {
                    id: id(&bus.id),
                    name: bus.name.clone(),
                    members: bus
                        .members
                        .iter()
                        .map(|member| BusMember {
                            index: member.index,
                            net: id(&member.net),
                            name: member.name.clone(),
                        })
                        .collect(),
                })
                .collect()
        }),
        connection_points: Some(
            drawing
                .points
                .iter()
                .map(|point| ConnectionPoint {
                    id: id(&point.id),
                    sheet: id(&point.sheet),
                    position_nm: point.position_nm.map(|value| value.to_string()),
                    kind: tag(point.kind),
                    terminal: point.pin.as_ref().map(terminal),
                })
                .collect(),
        ),
        memory: authored
            .and_then(|document| document.memory.as_ref())
            .map(|rows| {
                rows.iter()
                    .map(|row| Memory {
                        instance: id(&row.instance),
                        slot: id(&row.slot),
                        depth: row.depth,
                        word_bits: row.word_bits,
                        words: row.words.clone(),
                        asset: row.asset.as_ref().map(pin),
                    })
                    .collect()
            }),
        inputs: authored
            .and_then(|document| document.initial_inputs.as_ref())
            .map(|rows| {
                rows.iter()
                    .map(|row| Setting {
                        instance: id(&row.instance),
                        id: id(&row.pin),
                        value: match row.value {
                            native::LogicLevel::Low => "0",
                            native::LogicLevel::High => "1",
                        }
                        .into(),
                    })
                    .collect()
            }),
        controls: authored
            .and_then(|document| document.initial_controls.as_ref())
            .map(|rows| {
                rows.iter()
                    .map(|row| Setting {
                        instance: id(&row.instance),
                        id: id(&row.control),
                        value: row.value.clone(),
                    })
                    .collect()
            }),
        physical,
        presentation_json: Some(encode_opaque_json(json!({
            "description":drawing.description, "labels":drawing.labels, "sheet_ports":drawing.ports,
            "annotations":drawing.annotations, "annotation_styles":authored.and_then(|doc| doc.annotation_styles.as_ref()),
            "wires":drawing.wires,
            "pin_placements":drawing.points.iter().filter_map(|point| point.pin.as_ref().map(|pin| (&point.id,pin)))
                .map(|(id,pin)| (id.as_str(),json!({"placement":pin.placement,"symbol_pin":pin.symbol_pin}))).collect::<BTreeMap<_,_>>(),
        }))),
        extensions_json: Some(encode_opaque_json(json!({
            "schematic":drawing.extensions, "envelopes":extensions,
            "sheets":drawing.sheets.iter().filter_map(|sheet| sheet.extensions.as_ref().map(|value| (sheet.id.as_str(),value))).collect::<BTreeMap<_,_>>(),
            "nets":drawing.nets.iter().filter_map(|net| net.extensions.as_ref().map(|value| (net.id.as_str(),value))).collect::<BTreeMap<_,_>>(),
            "buses":drawing.buses.iter().flatten().filter_map(|bus| bus.extensions.as_ref().map(|value| (bus.id.as_str(),value))).collect::<BTreeMap<_,_>>(),
        }))),
    };
    graph.validate()?;
    Ok(ProjectedGraph { graph, issues })
}

type Documents<'a> = BTreeMap<
    &'a str,
    (
        native::EngineeringDocument,
        cirnet_format_project::Extensions,
    ),
>;

fn verify<'a>(
    input: &ProjectionInput<'a>,
) -> Result<(Documents<'a>, ResourceGraph<'a>), GraphError> {
    let limits = input.limits;
    if input.resources.len() > limits.max_resources {
        return Err(GraphError::new(
            "/provenance/resources",
            "resource selection exceeds project limits",
        ));
    }
    let manifest = input.manifest;
    let graph = manifest.resource_graph(limits).map_err(format_error)?;
    let mut selected = BTreeSet::new();
    let mut pending = vec![input.schematic];
    pending.extend(input.assembly);
    while let Some(id) = pending.pop() {
        if !selected.insert(id) {
            continue;
        }
        let resource = graph.get(id).ok_or_else(|| missing(id))?;
        if let Resource::Document(entry) = resource {
            for edge in graph.outgoing(ResourceOwner::Document(id)) {
                let schematic =
                    matches!(edge.target, Resource::Document(entry) if entry.kind == "schematic");
                if edge.link.relationship.is_hard()
                    || (entry.kind == "assembly"
                        && edge.link.relationship == Relationship::Reference
                        && schematic)
                {
                    pending.push(edge.target.id());
                }
            }
        }
    }
    let mut supplied = HashMap::new();
    let mut remaining = limits.max_total_bytes.min(MAX_GRAPH_BYTES as u64);
    for row in input.resources {
        if !selected.contains(row.id) || supplied.contains_key(row.id) {
            return Err(GraphError::new(
                "/provenance/resources",
                format!("unexpected or duplicate observation {}", row.id),
            ));
        }
        let checked = if let Some(bytes) = row.document {
            remaining = remaining.checked_sub(bytes.len() as u64).ok_or_else(|| {
                GraphError::new(
                    "/provenance/resources",
                    "document selection exceeds projection byte budget",
                )
            })?;
            let checked = native::CheckedEngineeringBytes::new(bytes);
            if checked.revision() != row.revision {
                return Err(GraphError::new(
                    "/provenance/resources",
                    format!("document {} has a different byte revision", row.id),
                ));
            }
            Some(checked)
        } else {
            None
        };
        supplied.insert(row.id, (row.revision, checked));
    }
    if supplied.len() != selected.len() {
        return Err(GraphError::new(
            "/provenance/resources",
            "missing a selected resource revision",
        ));
    }
    let mut scope = manifest.clone();
    scope
        .documents
        .retain(|entry| selected.contains(entry.id.as_str()));
    scope
        .assets
        .retain(|entry| selected.contains(entry.id.as_str()));
    scope
        .libraries
        .retain(|entry| selected.contains(entry.id.as_str()));
    scope
        .links
        .retain(|link| selected.contains(link.target.as_str()));
    let mut index = native::EngineeringIndex::new();
    let mut documents = BTreeMap::new();
    for entry in &mut scope.documents {
        entry
            .links
            .retain(|link| selected.contains(link.target.as_str()));
        if native::EngineeringSchema::for_entry(entry).is_none() {
            continue;
        }
        let (_, checked) = supplied
            .get_mut(entry.id.as_str())
            .expect("selected document");
        let bytes = checked.take().ok_or_else(|| missing(&entry.id))?;
        let decoded = index
            .observe_decoded(entry, bytes, limits)
            .map_err(format_error)?
            .ok_or_else(|| {
                format_error(cirnet_format_project::Error::Unsupported {
                    domain: "engineering schema",
                    version: entry.schema_version.clone(),
                })
            })?;
        let id = *selected.get(entry.id.as_str()).expect("selected document");
        documents.insert(id, decoded);
    }
    index
        .validate(&scope, limits, |resource| {
            supplied
                .get(resource.id())
                .map(|(revision, _)| (*revision).clone())
                .ok_or_else(|| cirnet_format_project::Error::Missing(resource.id().into()))
        })
        .map_err(format_error)?;
    Ok((documents, graph))
}

#[derive(Default)]
struct Catalog<'a> {
    components: HashMap<(&'a str, &'a str, &'a str), &'a native::Component>,
    ports: HashMap<(&'a str, &'a str, &'a str), &'a [native::SignalPort]>,
    boards: HashMap<(&'a str, &'a str, &'a str), &'a native::BoardDefinition>,
    packages: HashMap<(&'a str, &'a str, &'a str), &'a native::PhysicalPackage>,
    profiles: HashMap<(&'a str, &'a str, &'a str), &'a native::MechanicalProfile>,
}

impl<'a> Catalog<'a> {
    fn new(documents: &'a Documents<'a>) -> Self {
        let mut index = Self::default();
        for (&id, (document, _)) in documents {
            let library = match document {
                native::EngineeringDocument::Library(doc) => doc,
                native::EngineeringDocument::AuthoredLibrary(doc) => {
                    for row in doc.ports.iter().flatten() {
                        index.ports.insert(
                            (id, row.component.as_str(), row.revision.as_str()),
                            &row.ports,
                        );
                    }
                    for row in doc.boards.iter().flatten() {
                        index
                            .boards
                            .insert((id, row.id.as_str(), row.revision.as_str()), row);
                    }
                    for row in doc.packages.iter().flatten() {
                        index
                            .packages
                            .insert((id, row.id.as_str(), row.revision.as_str()), row);
                    }
                    for row in doc.mechanics.iter().flatten() {
                        index
                            .profiles
                            .insert((id, row.id.as_str(), row.revision.as_str()), row);
                    }
                    &doc.library
                }
                _ => continue,
            };
            for component in &library.components {
                index.components.insert(
                    (id, component.id.as_str(), component.revision.as_str()),
                    component,
                );
            }
        }
        index
    }
}

fn logical_instances(
    schematic: &native::Schematic,
    catalog: &Catalog<'_>,
) -> Result<Vec<Instance>, GraphError> {
    let mut result = Vec::with_capacity(schematic.instances.len());
    for row in &schematic.instances {
        let reference = &row.component;
        let key = (
            reference.library.library.resource.as_str(),
            reference.component.as_str(),
            reference.revision.as_str(),
        );
        let component = catalog.components.get(&key).ok_or_else(|| missing(key.1))?;
        let port_catalog: HashMap<_, _> = catalog
            .ports
            .get(&key)
            .into_iter()
            .flat_map(|rows| rows.iter())
            .map(|row| (&row.pin, row))
            .collect();
        result.push(Instance {
            id: id(&row.id),
            component: component_identity(reference),
            ports: component.pins.iter().map(|logical| {
                let definition = port_catalog.get(&logical.id);
                let direction = definition.map_or_else(|| match logical.function {
                    native::PinFunction::Bidirectional => "inout".into(),
                    other => tag(other),
                }, |port| tag(port.direction));
                Port { id: id(&logical.id), direction: Some(direction), domain: definition.and_then(|port| port.domain.map(tag)), width: definition.map(|port| port.width) }
            }).collect(),
            placements: Some(row.units.iter().map(|unit| Placement {
                id: id(&unit.id), sheet: id(&unit.sheet), symbol: id(&unit.symbol), unit: id(&unit.unit),
                position_nm: unit.position_nm.map(|value| value.to_string()),
                orientation: tag(unit.orientation), mirrored: unit.mirrored,
            }).collect()),
            parameters: row.parameters.as_ref().map(|rows| rows.iter().map(|row| Parameter {
                id: id(&row.id), value: row.value.to_string(), unit: tag(row.unit), tolerance_ppm: row.tolerance_ppm,
            }).collect()),
            properties_json: Some(encode_opaque_json(json!({
                "reference":row.reference,"extensions":row.extensions,
                "placement_extensions":row.units.iter().filter_map(|unit| unit.extensions.as_ref().map(|value| (unit.id.as_str(),value))).collect::<BTreeMap<_,_>>(),
            }))),
        });
    }
    Ok(result)
}

fn nets(
    schematic: &native::Schematic,
    authored: Option<&native::AuthoredSchematic>,
) -> Result<Vec<Net>, GraphError> {
    let connectivity = schematic.netlist().map_err(format_error)?;
    let domains: HashMap<_, _> = authored
        .and_then(|doc| doc.net_domains.as_ref())
        .into_iter()
        .flatten()
        .map(|row| (&row.net, row.domain))
        .collect();
    Ok(schematic
        .nets
        .iter()
        .map(|row| Net {
            id: id(&row.id),
            name: row.name.clone(),
            domain: domains.get(&row.id).copied().map(tag),
            terminals: connectivity[&row.id]
                .iter()
                .map(terminal)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
            points: Some(row.points.iter().map(id).collect()),
            directed_edges: None,
        })
        .collect())
}

fn physical(
    document: &native::EngineeringDocument,
    catalog: &Catalog<'_>,
    schematic: &str,
    issues: &mut Vec<ProjectionIssue>,
) -> Result<Physical, GraphError> {
    let (assembly, authored) = match document {
        native::EngineeringDocument::Assembly(value) => (value, None),
        native::EngineeringDocument::AuthoredAssembly(value) => (&value.assembly, Some(value)),
        _ => {
            return Err(GraphError::new(
                "/physical",
                "selection must name an assembly",
            ));
        }
    };
    assembly.world_transforms(None).map_err(format_error)?;
    if assembly.constraints.is_some()
        || assembly.joints.is_some()
        || assembly.configurations.is_some()
        || assembly
            .instances
            .iter()
            .any(|row| row.anchors.is_some() || row.extensions.is_some())
    {
        issues.push(ProjectionIssue {
            code: "ASSEMBLY_DETAILS_OUTSIDE_PROFILE", path: "/physical".into(),
            message: "assembly constraints, joints, configurations, anchors and authored extensions remain in the pinned source",
        });
    }
    let parts: HashMap<_, _> = authored
        .and_then(|value| value.parts.as_ref())
        .into_iter()
        .flatten()
        .map(|row| (&row.instance, row))
        .collect();
    let mut instances = Vec::with_capacity(assembly.instances.len());
    for row in &assembly.instances {
        if let Some(reference) = &row.schematic
            && reference.document.resource.as_str() != schematic
        {
            return Err(GraphError::new(
                "/physical/instances",
                "assembly references a different schematic",
            ));
        }
        let component = row
            .component
            .as_ref()
            .or_else(|| parts.get(&row.id).map(|part| &part.component));
        let mut terminal_ports = Vec::new();
        if let (Some(reference), Some(_)) = (component, &row.schematic) {
            let key = (
                reference.library.library.resource.as_str(),
                reference.component.as_str(),
                reference.revision.as_str(),
            );
            let definition = catalog.components.get(&key).ok_or_else(|| missing(key.1))?;
            let variant = definition
                .variants
                .iter()
                .find(|item| item.id == reference.variant)
                .ok_or_else(|| missing(reference.variant.as_str()))?;
            if let Some(package) = &variant.package {
                terminal_ports.extend(package.terminals.iter().filter_map(|terminal| {
                    terminal.logical_pin.as_ref().map(|pin| TerminalPort {
                        terminal: id(&terminal.id),
                        port: id(pin),
                    })
                }));
            }
        }
        let package = parts
            .get(&row.id)
            .map(|part| {
                let key = (
                    part.component.library.library.resource.as_str(),
                    part.package.as_str(),
                    part.package_revision.as_str(),
                );
                let definition = catalog.packages.get(&key).ok_or_else(|| missing(key.1))?;
                let profile_geometry = part
                    .profile
                    .as_ref()
                    .zip(part.profile_revision.as_ref())
                    .and_then(|(profile, revision)| {
                        catalog
                            .profiles
                            .get(&(key.0, profile.as_str(), revision.as_str()))
                    })
                    .and_then(|profile| profile.geometry.as_ref())
                    .map(pin);
                Ok(Package {
                    id: id(&part.package),
                    revision: id(&part.package_revision),
                    profile: part.profile.as_ref().map(id),
                    profile_revision: part.profile_revision.as_ref().map(id),
                    geometry_revision: part.geometry_revision.as_ref().map(id),
                    geometry: definition.geometry.as_ref().map(pin),
                    profile_geometry,
                })
            })
            .transpose()?;
        instances.push(PhysicalInstance {
            id: id(&row.id),
            parent: row.parent.as_ref().map(id),
            schematic_instance: row
                .schematic
                .as_ref()
                .map(|reference| id(&reference.instance)),
            translation_mm: row.transform.translation_mm,
            rotation_xyzw: row.transform.rotation_xyzw,
            scale: row.transform.scale,
            model: row.model.as_ref().map(pin),
            package,
            component: component.map(component_identity),
            terminal_ports: (!terminal_ports.is_empty()).then_some(terminal_ports),
        });
    }
    let mut boards = Vec::new();
    for placed in authored
        .and_then(|value| value.boards.as_ref())
        .into_iter()
        .flatten()
    {
        let reference = &placed.board;
        let key = (
            reference.library.library.resource.as_str(),
            reference.board.as_str(),
            reference.revision.as_str(),
        );
        let board = catalog.boards.get(&key).ok_or_else(|| missing(key.1))?;
        let nodes = board.contact_nodes().map_err(format_error)?;
        boards.push(Board {
            instance: id(&placed.instance),
            id: id(&reference.board),
            revision: id(&reference.revision),
            library: Some(library(&reference.library)),
            model: board.model.as_ref().map(pin),
            insertion: board.insertion.as_ref().map(pin),
            contacts: board
                .contacts
                .iter()
                .map(|contact| Contact {
                    id: id(&contact.id),
                    position_mm: contact.position_mm,
                    node: nodes.get(&contact.id).copied().flatten().map(id),
                })
                .collect(),
        });
    }
    let mounts = authored
        .and_then(|doc| doc.mounts.as_ref())
        .into_iter()
        .flatten()
        .map(|row| Mount {
            instance: id(&row.instance),
            board: id(&row.board),
            mode: tag(row.mode),
            contacts: row
                .contacts
                .iter()
                .map(|row| ContactBinding {
                    terminal: id(&row.terminal),
                    contact: id(&row.contact),
                })
                .collect(),
            leads: row.leads.as_ref().map(|rows| {
                rows.iter()
                    .map(|lead| Lead {
                        terminal: id(&lead.terminal),
                        points_mm: lead.control_points_mm.clone(),
                    })
                    .collect()
            }),
            routing_template: row.routing_template.as_ref().map(id),
        })
        .collect();
    let jumpers = authored.and_then(|doc| doc.jumpers.as_ref()).map(|rows| rows.iter().map(|row| Jumper {
        id: id(&row.id), start: contact(&row.start), end: contact(&row.end),
        properties_json: Some(encode_opaque_json(json!({
            "mode":row.mode,"points":row.points,"color_rgb":row.color_rgb,"diameter_mm":row.diameter_mm,
            "layer":row.layer,"height_mm":row.height_mm,"frame":row.frame,"extensions":row.extensions,
        }))),
    }).collect());
    let links = assembly
        .extensions
        .as_ref()
        .and_then(|properties| properties.values().get(ASSEMBLY_PHYSICAL_LINKS_EXTENSION))
        .map(|value| {
            Vec::<PhysicalLink>::deserialize(value)
                .map_err(|error| GraphError::new("/physical/links", error.to_string()))
        })
        .transpose()?;
    Ok(Physical {
        instances,
        boards,
        mounts,
        jumpers,
        links,
    })
}

fn tag(value: impl serde::Serialize) -> String {
    serde_json::to_value(value)
        .expect("enum serialization")
        .as_str()
        .expect("string enum")
        .into()
}

#[cfg(test)]
mod physical_link_tests {
    use super::*;

    #[test]
    fn projects_only_the_versioned_assembly_link_extension() {
        let extension = json!([{
            "id":"feed",
            "start":{"kind":"port","instance":"supply","port":"plus"},
            "end":{"kind":"contact","board":"bench","contact":"A1"},
            "properties_json":"{\"route\":\"free\"}"
        }]);
        let mut source = json!({"name":"bench","instances":[],"extensions":{
            (ASSEMBLY_PHYSICAL_LINKS_EXTENSION):extension,
            "lab.notes":[true],
        }});
        let documents = Documents::new();
        let catalog = Catalog::new(&documents);
        let projection = |source| {
            let assembly =
                native::EngineeringDocument::Assembly(serde_json::from_value(source).unwrap());
            physical(&assembly, &catalog, "drawing", &mut Vec::new())
        };
        let projected = projection(source.clone()).unwrap();
        assert_eq!(serde_json::to_value(projected.links).unwrap(), extension);
        source["extensions"][ASSEMBLY_PHYSICAL_LINKS_EXTENSION][0]["start"]["kind"] =
            json!("geometry");
        assert_eq!(projection(source).unwrap_err().path, "/physical/links");
    }
}
fn id(value: &native::Id) -> String {
    value.as_str().into()
}
fn pin(value: &native::PinnedResource) -> PinnedResource {
    PinnedResource {
        id: id(&value.resource),
        sha256: value.sha256.to_string(),
    }
}
fn library(value: &native::LibraryReference) -> LibraryRevision {
    LibraryRevision {
        id: id(&value.library.resource),
        version: id(&value.version),
        sha256: value.library.sha256.to_string(),
    }
}
fn component_identity(reference: &native::ComponentReference) -> ComponentIdentity {
    ComponentIdentity {
        type_id: None,
        library: Some(library(&reference.library)),
        component_id: Some(id(&reference.component)),
        revision: Some(id(&reference.revision)),
        variant: Some(id(&reference.variant)),
    }
}
fn terminal(value: &native::PinInstance) -> Terminal {
    Terminal {
        instance: id(&value.instance),
        port: id(&value.logical_pin),
    }
}
fn contact(value: &native::ContactEndpoint) -> ContactEndpoint {
    ContactEndpoint {
        board: id(&value.board),
        contact: id(&value.contact),
    }
}
fn missing(id: &str) -> GraphError {
    GraphError::new(
        "/provenance/resources",
        format!("missing supported resource {id}"),
    )
}
fn format_error(error: cirnet_format_project::Error) -> GraphError {
    GraphError::new("", error.to_string())
}
