use cirnet_contracts_native::hardware_v2::FILE_DESCRIPTOR_SET;
use cirnet_contracts_native::validation::{Registry, ValidationError};
use cirnet_contracts_native::wire_json;
use cirnet_contracts_native::{circuit_graph, generator};
use std::error::Error;
use std::ffi::{OsStr, OsString};
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str =
    "cirnet-contracts generate-sdk <source-root> <output-root> <node-tools> [openapi]
cirnet-contracts generate-runtime-catalogs <source-root> <output-root>
cirnet-contracts validate <source-root> <contract> <profile>
cirnet-contracts descriptor";

fn validate(root: &OsStr, name: &OsStr, profile: &OsStr) -> Result<ExitCode, Box<dyn Error>> {
    let name = name.to_str().ok_or("contract must be valid UTF-8")?;
    let profile = profile.to_str().ok_or("profile must be valid UTF-8")?;
    let value = if name == "CircuitGraphV13" {
        let input = exchange_input()?;
        wire_json::parse_unique(&input)?
    } else {
        let input = io::read_to_string(io::stdin().lock())?;
        wire_json::parse(input.as_bytes())?
    };
    let registry = Registry::load(Path::new(root))?;
    match registry.validate(name, profile, &value) {
        Ok(value) => {
            let mut output = io::stdout().lock();
            serde_json::to_writer(&mut output, &value)?;
            writeln!(output)?;
            Ok(ExitCode::SUCCESS)
        }
        Err(ValidationError::Invalid(issue)) => {
            let mut output = io::stderr().lock();
            serde_json::to_writer(&mut output, &issue)?;
            writeln!(output)?;
            Ok(ExitCode::from(2))
        }
        Err(error) => Err(error.into()),
    }
}

fn exchange_input() -> Result<Vec<u8>, Box<dyn Error>> {
    let mut source = Vec::new();
    io::stdin()
        .lock()
        .take(circuit_graph::MAX_GRAPH_BYTES as u64 + 1)
        .read_to_end(&mut source)?;
    if source.len() > circuit_graph::MAX_GRAPH_BYTES {
        return Err("CircuitGraph exceeds the exchange byte limit".into());
    }
    Ok(source)
}

fn run(args: &[OsString]) -> Result<ExitCode, Box<dyn Error>> {
    match args {
        [command, root, output, tools, openapi @ ..]
            if command == "generate-sdk" && openapi.len() <= 1 =>
        {
            generator::generate(
                Path::new(root),
                Path::new(output),
                Path::new(tools),
                openapi.first().map(Path::new),
            )?;
        }
        [command, root, output] if command == "generate-runtime-catalogs" => {
            generator::generate_runtime_catalogs(Path::new(root), Path::new(output))?;
        }
        [command, root, contract, profile] if command == "validate" => {
            return validate(root, contract, profile);
        }
        [command] if command == "descriptor" => {
            io::stdout().lock().write_all(FILE_DESCRIPTOR_SET)?;
        }
        [command] if command == "--help" || command == "-h" => {
            println!("{USAGE}");
        }
        _ => return Err(USAGE.into()),
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    run(&args).unwrap_or_else(|error| {
        eprintln!("{error}");
        ExitCode::FAILURE
    })
}
