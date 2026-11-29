use super::*;

/// Caller-approved mapping from legacy IDs to a supplied native authored layout.
/// An explicitly bound instance attests its catalog selection.
#[derive(Default)]
pub struct ImportBindings<'a> {
    pub instances: BTreeMap<&'a str, &'a str>,
    pub ports: BTreeMap<(&'a str, &'a str), &'a str>,
    pub nets: BTreeMap<&'a str, &'a str>,
}

pub struct SchematicImportPlan<'a> {
    pub bytes: Vec<u8>,
    pub original: &'a [u8],
    pub issues: Vec<MigrationIssue>,
}

/// Derive an authored schematic replacement using a caller-selected layout.
///
/// The target document and library pins are owned by the caller. The plan checks
/// Format Core's document invariants. Apply it through a project transaction to
/// recheck library revisions, dependent assembly pins and writer concurrency.
pub fn plan_schematic_import<'a>(
    source: &'a [u8],
    target: &DocumentEntry,
    layout: &[u8],
    bindings: &ImportBindings<'_>,
    limits: &Limits,
) -> Result<SchematicImportPlan<'a>, GraphError> {
    let graph = CircuitGraphV13::parse(source)?;
    let (document, extensions) =
        native::EngineeringDocument::decode(target, layout, limits).map_err(format_error)?;
    let native::EngineeringDocument::AuthoredSchematic(mut document) = document else {
        return Err(GraphError::new(
            "/schematic",
            "an authored schematic 1.1 layout is required",
        ));
    };
    let legacy = matches!(graph.provenance, Provenance::Legacy { .. });
    let instance_ids = validate_instances(&graph, &document.schematic, bindings, legacy)?;
    let mut points_by_pin = HashMap::new();
    let points: HashMap<_, _> = document
        .schematic
        .points
        .iter()
        .map(|point| (point.id.as_str(), point))
        .collect();
    for point in &document.schematic.points {
        if let Some(pin) = &point.pin {
            points_by_pin
                .entry((pin.instance.as_str(), pin.logical_pin.as_str()))
                .or_insert_with(Vec::new)
                .push(point.id.clone());
        }
    }
    let mut issues = Vec::new();
    if graph.physical.is_some()
        || graph.presentation_json.is_some()
        || graph.extensions_json.is_some()
        || graph.instances.iter().any(|row| {
            row.properties_json.is_some() || row.parameters.is_some() || row.placements.is_some()
        })
        || graph.buses.is_some()
        || graph.sheets.is_some()
    {
        issues.push(MigrationIssue {
            code: "LAYOUT_RETAINED", path: "/schematic".into(),
            message: "layout, physical, parameter and opaque metadata changes require an explicit design edit",
        });
    }
    if graph.nets.iter().any(|row| row.directed_edges.is_some()) {
        issues.push(MigrationIssue {
            code: "DIRECTED_EDGES_PRESERVED",
            path: "/nets".into(),
            message: "legacy directed edges and edge metadata remain in the exchange source",
        });
    }
    let mut nets = Vec::new();
    let mut domains = Vec::new();
    let known_nets: HashMap<_, _> = document
        .schematic
        .nets
        .iter()
        .map(|row| (&row.id, row))
        .collect();
    for net in &graph.nets {
        let native_id = match bindings.nets.get(net.id.as_str()) {
            Some(value) => native_id(value)?,
            None if legacy => native_id(&legacy_native_id(&net.id)?)?,
            None => native_id(&net.id)?,
        };
        let mut terminals = BTreeSet::new();
        for terminal in &net.terminals {
            let (instance, port) = mapped_terminal(terminal, &instance_ids, bindings);
            if !terminals.insert((instance, port)) {
                return Err(GraphError::new(
                    "/nets",
                    "binding maps multiple terminals to one native pin",
                ));
            }
        }
        let native_points = if let Some(point_ids) = &net.points {
            let mut referenced = BTreeSet::new();
            let mut native_points = Vec::new();
            for point_id in point_ids {
                let point = points
                    .get(point_id.as_str())
                    .ok_or_else(|| missing(point_id))?;
                if let Some(pin) = &point.pin {
                    referenced.insert((pin.instance.as_str(), pin.logical_pin.as_str()));
                }
                native_points.push(point.id.clone());
            }
            if referenced != terminals {
                return Err(GraphError::new(
                    "/nets/points",
                    "layout pin membership differs from the exchange net",
                ));
            }
            native_points
        } else {
            let mut native_points = Vec::new();
            for terminal in terminals {
                match points_by_pin.get(&terminal).map(Vec::as_slice) {
                    Some([point]) => native_points.push(point.clone()),
                    _ => {
                        return Err(GraphError::new(
                            "/nets/terminals",
                            "terminal needs one unambiguous native point",
                        ));
                    }
                }
            }
            native_points
        };
        let extensions = known_nets
            .get(&native_id)
            .and_then(|net| net.extensions.clone());
        if let Some(domain) = &net.domain {
            domains.push(native::NetDomain {
                net: native_id.clone(),
                domain: serde_json::from_value(json!(domain))
                    .map_err(|error| GraphError::new("/nets/domain", error.to_string()))?,
            });
        }
        nets.push(native::Net {
            id: native_id,
            points: native_points,
            name: net.name.clone(),
            extensions,
        });
    }
    document.schematic.nets = nets;
    document.net_domains = (!domains.is_empty()).then_some(domains);
    document.memory = graph
        .memory
        .as_ref()
        .map(|rows| {
            rows.iter()
                .map(|row| {
                    let asset = row
                        .asset
                        .as_ref()
                        .map(|pin| {
                            serde_json::from_value(json!({"resource":pin.id,"sha256":pin.sha256}))
                                .map_err(|error| {
                                    GraphError::new("/memory/asset", error.to_string())
                                })
                        })
                        .transpose()?;
                    Ok(native::MemoryInitialization {
                        instance: native_id(instance_ids[row.instance.as_str()])?,
                        slot: native_id(&row.slot)?,
                        word_bits: row.word_bits,
                        depth: row.depth,
                        words: row.words.clone(),
                        asset,
                    })
                })
                .collect()
        })
        .transpose()?;
    document.initial_controls = graph
        .controls
        .as_ref()
        .map(|rows| {
            rows.iter()
                .map(|row| {
                    Ok(native::InitialControl {
                        instance: native_id(instance_ids[row.instance.as_str()])?,
                        control: native_id(&row.id)?,
                        value: row.value.clone(),
                    })
                })
                .collect()
        })
        .transpose()?;
    document.initial_inputs = graph
        .inputs
        .as_ref()
        .map(|rows| {
            rows.iter()
                .map(|row| {
                    let terminal = Terminal {
                        instance: row.instance.clone(),
                        port: row.id.clone(),
                    };
                    let (instance, port) = mapped_terminal(&terminal, &instance_ids, bindings);
                    let value = match row.value.as_str() {
                        "0" => native::LogicLevel::Low,
                        "1" => native::LogicLevel::High,
                        _ => {
                            return Err(GraphError::new(
                                "/inputs",
                                "native logic level requires 0 or 1",
                            ));
                        }
                    };
                    Ok(native::InitialInput {
                        instance: native_id(instance)?,
                        pin: native_id(port)?,
                        value,
                    })
                })
                .collect()
        })
        .transpose()?;
    let bytes = native::EngineeringDocument::AuthoredSchematic(document)
        .encode(target, extensions, limits)
        .map_err(format_error)?;
    Ok(SchematicImportPlan {
        bytes,
        original: source,
        issues,
    })
}

fn validate_instances<'a>(
    graph: &'a CircuitGraphV13,
    layout: &native::Schematic,
    bindings: &ImportBindings<'a>,
    legacy: bool,
) -> Result<HashMap<&'a str, &'a str>, GraphError> {
    let mut used = BTreeSet::new();
    let existing: HashMap<_, _> = layout
        .instances
        .iter()
        .map(|row| (row.id.as_str(), row))
        .collect();
    let mut ids = HashMap::new();
    for instance in &graph.instances {
        let exchange_id = instance.id.as_str();
        let selected = bindings.instances.get(exchange_id).copied();
        if legacy && selected.is_none() {
            return Err(GraphError::new(
                "/instances",
                "legacy component requires an explicit native layout binding",
            ));
        }
        let selected = selected.unwrap_or(exchange_id);
        if !used.insert(selected) {
            return Err(GraphError::new(
                "/instances",
                "instance bindings reuse one native identity",
            ));
        }
        let row = existing.get(selected).ok_or_else(|| missing(selected))?;
        if !legacy {
            let pinned = &row.component;
            let exact = instance.component.library.as_ref().is_some_and(|library| {
                library.id == pinned.library.library.resource.as_str()
                    && library.version == pinned.library.version.as_str()
                    && library.sha256 == pinned.library.library.sha256.as_str()
            }) && instance.component.component_id.as_deref()
                == Some(pinned.component.as_str())
                && instance.component.revision.as_deref() == Some(pinned.revision.as_str())
                && instance.component.variant.as_deref() == Some(pinned.variant.as_str());
            if !exact {
                return Err(GraphError::new(
                    "/instances",
                    "native layout component revision differs from exchange",
                ));
            }
        }
        ids.insert(exchange_id, selected);
    }
    if used.len() != existing.len() {
        return Err(GraphError::new(
            "/instances",
            "import layout and exchange must select the same instance set",
        ));
    }
    Ok(ids)
}

fn mapped_terminal<'a>(
    terminal: &'a Terminal,
    instances: &HashMap<&str, &'a str>,
    bindings: &ImportBindings<'a>,
) -> (&'a str, &'a str) {
    let instance = terminal.instance.as_str();
    let port = terminal.port.as_str();
    (
        instances[instance],
        bindings
            .ports
            .get(&(instance, port))
            .copied()
            .unwrap_or(port),
    )
}

fn native_id(value: &str) -> Result<native::Id, GraphError> {
    native::Id::new(value).map_err(format_error)
}
