use serde::{Deserialize, Serialize};

macro_rules! record {
    ($(#[$doc:meta])* $name:ident { $($field:ident: $t:ty),* ; $($optional:ident: $o:ty),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
        #[serde(deny_unknown_fields)]
        pub struct $name {
            $(pub $field: $t,)*
            $(#[serde(default, skip_serializing_if = "Option::is_none")]
            pub $optional: Option<$o>,)*
        }
    };
}

record! {
    /// Circuit exchange for new workflows, independent of storage and execution.
    CircuitGraphV13 {
        schema_version: String, circuit_id: String, provenance: Provenance,
        instances: Vec<Instance>, nets: Vec<Net>;
        sheets: Vec<Sheet>, buses: Vec<Bus>, connection_points: Vec<ConnectionPoint>,
        memory: Vec<Memory>, inputs: Vec<Setting>, controls: Vec<Setting>, physical: Physical,
        presentation_json: String, extensions_json: String,
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Provenance {
    Legacy {
        source_version: String,
        source_sha256: String,
    },
    Native {
        project_id: String,
        manifest_sha256: String,
        schematic_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        assembly_id: Option<String>,
        resources: Vec<ResourceRevision>,
    },
}

record! { ResourceRevision { id: String, kind: String, sha256: String; schema_version: String } }
record! { LibraryRevision { id: String, version: String, sha256: String; } }
record! {
    ComponentIdentity {
        ; type_id: String, library: LibraryRevision, component_id: String, revision: String,
        variant: String,
    }
}
record! { Port { id: String; direction: String, domain: String, width: u32 } }
record! {
    Placement {
        id: String, sheet: String, symbol: String, unit: String, position_nm: [String; 2],
        orientation: String; mirrored: bool,
    }
}
record! { Parameter { id: String, value: String, unit: String; tolerance_ppm: u32 } }
record! {
    Instance {
        id: String, component: ComponentIdentity, ports: Vec<Port>;
        placements: Vec<Placement>, parameters: Vec<Parameter>, properties_json: String,
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Terminal {
    pub instance: String,
    pub port: String,
}

record! { DirectedEdge { source: Terminal, destination: Terminal; metadata_json: String } }
record! {
    Net {
        id: String, terminals: Vec<Terminal>;
        name: String, domain: String, points: Vec<String>, directed_edges: Vec<DirectedEdge>,
    }
}
record! { Sheet { id: String, name: String; parent: String } }
record! { BusMember { index: u32, net: String; name: String } }
record! { Bus { id: String, members: Vec<BusMember>; name: String } }
record! {
    ConnectionPoint {
        id: String, sheet: String, position_nm: [String; 2], kind: String; terminal: Terminal,
    }
}
record! { PinnedResource { id: String, sha256: String; } }
record! {
    Memory {
        instance: String, slot: String, word_bits: u32, depth: u32;
        words: Vec<String>, asset: PinnedResource,
    }
}
record! { Setting { instance: String, id: String, value: String; } }
record! {
    Package {
        id: String, revision: String; profile: String, profile_revision: String,
        geometry_revision: String, geometry: PinnedResource, profile_geometry: PinnedResource,
    }
}
record! {
    PhysicalInstance {
        id: String, translation_mm: [f64; 3], rotation_xyzw: [f64; 4], scale: [f64; 3];
        parent: String, schematic_instance: String, model: PinnedResource, package: Package,
        component: ComponentIdentity, terminal_ports: Vec<TerminalPort>,
    }
}
record! { TerminalPort { terminal: String, port: String; } }
record! { Contact { id: String, position_mm: [f64; 3]; node: String } }
record! {
    Board {
        instance: String, id: String, revision: String, contacts: Vec<Contact>;
        library: LibraryRevision, model: PinnedResource, insertion: PinnedResource,
    }
}
record! { ContactBinding { terminal: String, contact: String; } }
record! { Lead { terminal: String, points_mm: Vec<[f64; 3]>; } }
record! {
    Mount {
        instance: String, board: String, mode: String, contacts: Vec<ContactBinding>;
        leads: Vec<Lead>, routing_template: String,
    }
}
record! { ContactEndpoint { board: String, contact: String; } }
record! { Jumper { id: String, start: ContactEndpoint, end: ContactEndpoint; properties_json: String } }

/// Electrical attachment on an explicit physical instance or board contact.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PhysicalEndpoint {
    Contact { board: String, contact: String },
    Port { instance: String, port: String },
}

record! {
    PhysicalLink { id: String, start: PhysicalEndpoint, end: PhysicalEndpoint; properties_json: String }
}
record! {
    Physical {
        instances: Vec<PhysicalInstance>, boards: Vec<Board>, mounts: Vec<Mount>;
        jumpers: Vec<Jumper>, links: Vec<PhysicalLink>,
    }
}
