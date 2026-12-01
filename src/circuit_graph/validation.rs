use super::*;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

type Check = Result<(), GraphError>;

fn require(condition: bool, path: &str, message: &str) -> Check {
    if condition {
        Ok(())
    } else {
        Err(GraphError::new(path, message))
    }
}

fn unique<T: Eq + Hash>(
    items: impl IntoIterator<Item = T>,
    path: &str,
) -> Result<HashSet<T>, GraphError> {
    let mut set = HashSet::new();
    for item in items {
        require(set.insert(item), path, "duplicate identity")?;
    }
    Ok(set)
}

fn hierarchy<'a>(rows: impl IntoIterator<Item = (&'a str, Option<&'a str>)>, path: &str) -> Check {
    let rows: HashMap<_, _> = rows.into_iter().collect();
    let mut done = HashSet::new();
    for &id in rows.keys() {
        let mut active = HashSet::new();
        let mut next = Some(id);
        while let Some(current) = next {
            if done.contains(current) {
                break;
            }
            require(active.insert(current), path, "parent cycle")?;
            next = *rows
                .get(current)
                .ok_or_else(|| GraphError::new(path, "missing parent"))?;
        }
        done.extend(active);
    }
    Ok(())
}

fn opaque(value: Option<&str>, path: &str) -> Check {
    if let Some(value) = value {
        let decoded = wire_json::parse(value.as_bytes())
            .map_err(|error| GraphError::new(path, error.to_string()))?;
        require(decoded.is_object(), path, "expected an encoded JSON object")?;
    }
    Ok(())
}

fn nanometres(position: &[String; 2], path: &str) -> Check {
    require(
        position.iter().all(|value| value.parse::<i64>().is_ok()),
        path,
        "nanometre coordinate outside i64",
    )
}

impl CircuitGraphV13 {
    pub(super) fn check_semantics(&self) -> Check {
        let instances = unique(
            self.instances.iter().map(|row| row.id.as_str()),
            "/instances",
        )?;
        let sheets = self.sheets.as_deref().unwrap_or_default();
        let sheet_ids = unique(sheets.iter().map(|row| row.id.as_str()), "/sheets")?;
        hierarchy(
            sheets
                .iter()
                .map(|row| (row.id.as_str(), row.parent.as_deref())),
            "/sheets",
        )?;
        let mut ports = HashMap::with_capacity(instances.len());
        for row in &self.instances {
            let ids = unique(
                row.ports.iter().map(|port| port.id.as_str()),
                "/instances/ports",
            )?;
            ports.insert(row.id.as_str(), ids);
            opaque(row.properties_json.as_deref(), "/instances/properties_json")?;
            let placements = row.placements.as_deref().unwrap_or_default();
            unique(
                placements.iter().map(|row| &row.id),
                "/instances/placements",
            )?;
            for placement in placements {
                require(
                    sheet_ids.contains(placement.sheet.as_str()),
                    "/instances/placements",
                    "unknown placement sheet",
                )?;
                nanometres(&placement.position_nm, "/instances/placements/position_nm")?;
            }
            unique(
                row.parameters.iter().flatten().map(|row| &row.id),
                "/instances/parameters",
            )?;
        }
        let terminal_exists = |terminal: &Terminal| {
            ports
                .get(terminal.instance.as_str())
                .is_some_and(|ports| ports.contains(terminal.port.as_str()))
        };
        let mut points = HashMap::new();
        for point in self.connection_points.iter().flatten() {
            require(
                points.insert(point.id.as_str(), point).is_none(),
                "/connection_points",
                "duplicate point identity",
            )?;
            require(
                sheet_ids.contains(point.sheet.as_str()),
                "/connection_points",
                "unknown point sheet",
            )?;
            nanometres(&point.position_nm, "/connection_points/position_nm")?;
            require(
                if point.kind == "pin" {
                    point.terminal.as_ref().is_some_and(terminal_exists)
                } else {
                    point.terminal.is_none()
                },
                "/connection_points/terminal",
                "only pin points carry an existing logical terminal",
            )?;
        }

        let net_ids = unique(self.nets.iter().map(|net| net.id.as_str()), "/nets")?;
        let mut used_points = HashSet::new();
        let mut used_terminals = HashSet::new();
        for net in &self.nets {
            let terminals = unique(&net.terminals, "/nets/terminals")?;
            for terminal in &net.terminals {
                require(
                    terminal_exists(terminal),
                    "/nets/terminals",
                    "unknown logical terminal",
                )?;
                require(
                    used_terminals.insert(terminal),
                    "/nets/terminals",
                    "logical terminal belongs to multiple nets",
                )?;
            }
            for point in net.points.iter().flatten() {
                let row = points
                    .get(point.as_str())
                    .ok_or_else(|| GraphError::new("/nets/points", "unknown point"))?;
                require(
                    used_points.insert(point),
                    "/nets/points",
                    "point belongs to multiple nets",
                )?;
                require(
                    row.terminal
                        .as_ref()
                        .is_none_or(|terminal| terminals.contains(terminal)),
                    "/nets/points",
                    "point terminal is outside the net",
                )?;
            }
            for edge in net.directed_edges.iter().flatten() {
                require(
                    terminals.contains(&edge.source) && terminals.contains(&edge.destination),
                    "/nets/directed_edges",
                    "edge endpoints are outside the net",
                )?;
                opaque(
                    edge.metadata_json.as_deref(),
                    "/nets/directed_edges/metadata_json",
                )?;
            }
        }

        let buses = self.buses.as_deref().unwrap_or_default();
        unique(buses.iter().map(|row| &row.id), "/buses")?;
        for bus in buses {
            unique(
                bus.members.iter().map(|member| member.index),
                "/buses/members",
            )?;
            require(
                bus.members
                    .iter()
                    .all(|member| net_ids.contains(member.net.as_str())),
                "/buses/members",
                "unknown bus net",
            )?;
        }

        self.check_persistent(&instances, &ports)?;
        if let Some(physical) = &self.physical {
            physical.check_semantics(&ports)?;
        }
        self.check_provenance()?;
        opaque(self.presentation_json.as_deref(), "/presentation_json")?;
        opaque(self.extensions_json.as_deref(), "/extensions_json")
    }

    fn check_persistent(
        &self,
        instances: &HashSet<&str>,
        ports: &HashMap<&str, HashSet<&str>>,
    ) -> Check {
        for (settings, path) in [(&self.inputs, "/inputs"), (&self.controls, "/controls")] {
            unique(
                settings
                    .iter()
                    .flatten()
                    .map(|row| (&row.instance, &row.id)),
                path,
            )?;
            for row in settings.iter().flatten() {
                require(
                    instances.contains(row.instance.as_str()),
                    path,
                    "unknown setting instance",
                )?;
                if path == "/inputs" {
                    require(
                        ports[row.instance.as_str()].contains(row.id.as_str()),
                        path,
                        "unknown input port",
                    )?;
                }
            }
        }
        unique(
            self.memory
                .iter()
                .flatten()
                .map(|row| (&row.instance, &row.slot)),
            "/memory",
        )?;
        for row in self.memory.iter().flatten() {
            require(
                instances.contains(row.instance.as_str()),
                "/memory",
                "unknown memory instance",
            )?;
            if let Some(words) = &row.words {
                require(
                    row.depth as usize == words.len(),
                    "/memory/words",
                    "word count differs from depth",
                )?;
                for word in words {
                    let fits = u64::from_str_radix(word, 16)
                        .is_ok_and(|value| u64::BITS - value.leading_zeros() <= row.word_bits);
                    require(fits, "/memory/words", "word exceeds the declared width")?;
                }
            }
        }
        Ok(())
    }

    fn check_provenance(&self) -> Check {
        let Provenance::Native {
            schematic_id,
            assembly_id,
            resources,
            ..
        } = &self.provenance
        else {
            return Ok(());
        };
        unique(resources.iter().map(|row| &row.id), "/provenance/resources")?;
        let revisions: HashMap<_, _> = resources.iter().map(|row| (row.id.as_str(), row)).collect();
        require(
            revisions
                .get(schematic_id.as_str())
                .is_some_and(|row| row.kind == "schematic"),
            "/provenance/schematic_id",
            "missing schematic source revision",
        )?;
        require(
            assembly_id
                .as_deref()
                .is_none_or(|id| revisions.get(id).is_some_and(|row| row.kind == "assembly")),
            "/provenance/assembly_id",
            "missing assembly source revision",
        )?;
        let check = |id: &str, digest: &str| {
            require(
                revisions.get(id).is_some_and(|row| row.sha256 == digest),
                "/provenance/resources",
                "missing exact resource revision",
            )
        };
        for row in &self.instances {
            let library = row.component.library.as_ref().ok_or_else(|| {
                GraphError::new(
                    "/instances/component",
                    "native component requires a library revision",
                )
            })?;
            check(&library.id, &library.sha256)?;
        }
        for asset in self
            .memory
            .iter()
            .flatten()
            .filter_map(|row| row.asset.as_ref())
        {
            check(&asset.id, &asset.sha256)?;
        }
        if let Some(physical) = &self.physical {
            for row in &physical.instances {
                if let Some(component) = &row.component {
                    let library = component.library.as_ref().ok_or_else(|| {
                        GraphError::new(
                            "/physical/instances/component",
                            "native component requires a library revision",
                        )
                    })?;
                    check(&library.id, &library.sha256)?;
                }
                for pin in [
                    row.model.as_ref(),
                    row.package
                        .as_ref()
                        .and_then(|package| package.geometry.as_ref()),
                    row.package
                        .as_ref()
                        .and_then(|package| package.profile_geometry.as_ref()),
                ]
                .into_iter()
                .flatten()
                {
                    check(&pin.id, &pin.sha256)?;
                }
            }
            for board in &physical.boards {
                if let Some(library) = &board.library {
                    check(&library.id, &library.sha256)?;
                }
                for pin in [&board.model, &board.insertion].into_iter().flatten() {
                    check(&pin.id, &pin.sha256)?;
                }
            }
        }
        Ok(())
    }
}

impl Physical {
    fn check_semantics(&self, logical: &HashMap<&str, HashSet<&str>>) -> Check {
        unique(
            self.instances.iter().map(|row| &row.id),
            "/physical/instances",
        )?;
        hierarchy(
            self.instances
                .iter()
                .map(|row| (row.id.as_str(), row.parent.as_deref())),
            "/physical/instances",
        )?;
        let instances: HashMap<_, _> = self
            .instances
            .iter()
            .map(|row| (row.id.as_str(), row))
            .collect();
        for row in &self.instances {
            let norm: f64 = row.rotation_xyzw.iter().map(|value| value * value).sum();
            require(
                (norm - 1.0).abs() <= 1e-9,
                "/physical/instances/rotation_xyzw",
                "rotation must be a unit quaternion",
            )?;
            require(
                row.schematic_instance
                    .as_deref()
                    .is_none_or(|id| logical.contains_key(id)),
                "/physical/instances",
                "unknown schematic instance",
            )?;
            if let Some(bindings) = &row.terminal_ports {
                let path = "/physical/instances/terminal_ports";
                unique(bindings.iter().map(|binding| &binding.terminal), path)?;
                let known = row
                    .schematic_instance
                    .as_deref()
                    .and_then(|id| logical.get(id));
                require(
                    known.is_some_and(|ports| {
                        bindings
                            .iter()
                            .all(|binding| ports.contains(binding.port.as_str()))
                    }),
                    path,
                    "physical terminal references an unknown schematic port",
                )?;
            }
            if let Some(package) = &row.package {
                let profile_fields = [
                    package.profile.as_ref(),
                    package.profile_revision.as_ref(),
                    package.geometry_revision.as_ref(),
                ];
                require(
                    profile_fields.iter().all(|value| value.is_some())
                        || profile_fields.iter().all(|value| value.is_none()),
                    "/physical/instances/package",
                    "incomplete mechanical profile revision",
                )?;
            }
        }
        unique(
            self.boards.iter().map(|row| &row.instance),
            "/physical/boards",
        )?;
        let mut boards = HashMap::new();
        for row in &self.boards {
            require(
                instances.contains_key(row.instance.as_str()),
                "/physical/boards",
                "unknown board instance",
            )?;
            boards.insert(
                row.instance.as_str(),
                unique(
                    row.contacts.iter().map(|contact| contact.id.as_str()),
                    "/physical/boards/contacts",
                )?,
            );
        }
        unique(
            self.mounts.iter().map(|row| &row.instance),
            "/physical/mounts",
        )?;
        for row in &self.mounts {
            let contacts = boards
                .get(row.board.as_str())
                .ok_or_else(|| GraphError::new("/physical/mounts", "unknown mount board"))?;
            require(
                instances
                    .get(row.instance.as_str())
                    .and_then(|part| part.parent.as_deref())
                    == Some(row.board.as_str()),
                "/physical/mounts",
                "mounted part must be relative to its board",
            )?;
            let terminals = unique(
                row.contacts.iter().map(|binding| binding.terminal.as_str()),
                "/physical/mounts/contacts",
            )?;
            require(
                row.contacts
                    .iter()
                    .all(|binding| contacts.contains(binding.contact.as_str())),
                "/physical/mounts/contacts",
                "unknown contact on mount board",
            )?;
            require(
                row.mode == "flexible" || (row.leads.is_none() && row.routing_template.is_none()),
                "/physical/mounts",
                "lead controls require flexible mode",
            )?;
            let leads = unique(
                row.leads
                    .iter()
                    .flatten()
                    .map(|lead| lead.terminal.as_str()),
                "/physical/mounts/leads",
            )?;
            require(
                leads.is_subset(&terminals),
                "/physical/mounts/leads",
                "lead terminal has no contact binding",
            )?;
        }
        let jumpers = self.jumpers.as_deref().unwrap_or_default();
        unique(jumpers.iter().map(|row| &row.id), "/physical/jumpers")?;
        for row in jumpers {
            for endpoint in [&row.start, &row.end] {
                require(
                    boards
                        .get(endpoint.board.as_str())
                        .is_some_and(|contacts| contacts.contains(endpoint.contact.as_str())),
                    "/physical/jumpers",
                    "unknown jumper endpoint",
                )?;
            }
            opaque(
                row.properties_json.as_deref(),
                "/physical/jumpers/properties_json",
            )?;
        }
        let links = self.links.as_deref().unwrap_or_default();
        unique(
            jumpers
                .iter()
                .map(|row| &row.id)
                .chain(links.iter().map(|row| &row.id)),
            "/physical/links",
        )?;
        let valid = |endpoint: &PhysicalEndpoint| match endpoint {
            PhysicalEndpoint::Contact { board, contact } => boards
                .get(board.as_str())
                .is_some_and(|contacts| contacts.contains(contact.as_str())),
            PhysicalEndpoint::Port { instance, port } => instances
                .get(instance.as_str())
                .and_then(|row| row.schematic_instance.as_deref())
                .and_then(|id| logical.get(id))
                .is_some_and(|ports| ports.contains(port.as_str())),
        };
        let mut seen = HashSet::new();
        for row in links {
            require(
                valid(&row.start) && valid(&row.end),
                "/physical/links",
                "unknown assembly port or board contact",
            )?;
            require(
                row.start != row.end
                    && (matches!(row.start, PhysicalEndpoint::Port { .. })
                        || matches!(row.end, PhysicalEndpoint::Port { .. })),
                "/physical/links",
                "a physical link needs distinct endpoints and an assembly port",
            )?;
            require(
                seen.insert(((&row.start).min(&row.end), (&row.start).max(&row.end))),
                "/physical/links",
                "duplicate physical link",
            )?;
            opaque(
                row.properties_json.as_deref(),
                "/physical/links/properties_json",
            )?;
        }
        Ok(())
    }
}
