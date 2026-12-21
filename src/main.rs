use serde::Serialize;
use std::env;
use std::fs;
use std::net::ToSocketAddrs;
use std::time::Instant;

#[derive(Serialize)]
struct Report {
    target: String,
    resolved_addresses: Vec<String>,
    http_status: Option<u16>,
    elapsed_ms: u128,
    error: Option<String>,
}

fn host_from_url(input: &str) -> Option<String> {
    let without_scheme = input
        .strip_prefix("https://")
        .or_else(|| input.strip_prefix("http://"))?;
    let host_port = without_scheme.split('/').next()?;
    let host = host_port.split(':').next()?;
    if host.is_empty() { None } else { Some(host.to_string()) }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: netpulse <http(s)://host> [--json report.json]");
        std::process::exit(2);
    }

    let target = args[0].clone();
    if !target.starts_with("http://") && !target.starts_with("https://") {
        eprintln!("Error: target must begin with http:// or https://");
        std::process::exit(2);
    }

    let started = Instant::now();
    let host = host_from_url(&target).unwrap_or_default();
    let addresses: Vec<String> = (host.as_str(), 0)
        .to_socket_addrs()
        .map(|items| items.map(|a| a.ip().to_string()).collect())
        .unwrap_or_default();

    println!("NetPulse — Network Diagnostics");
    println!("Target : {target}");
    println!("Host   : {}", if host.is_empty() { "unknown" } else { &host });
    if addresses.is_empty() {
        println!("DNS    : no addresses resolved");
    } else {
        println!("DNS    : {}", addresses.join(", "));
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build();

    let (status, error) = match client {
        Ok(client) => match client.get(&target).send() {
            Ok(response) => {
                let code = response.status().as_u16();
                println!("HTTP   : {code} ({})", response.status());
                (Some(code), None)
            }
            Err(err) => {
                println!("HTTP   : request failed — {err}");
                (None, Some(err.to_string()))
            }
        },
        Err(err) => {
            println!("HTTP   : client setup failed — {err}");
            (None, Some(err.to_string()))
        }
    };

    let report = Report {
        target,
        resolved_addresses: addresses,
        http_status: status,
        elapsed_ms: started.elapsed().as_millis(),
        error,
    };
    println!("Time   : {} ms", report.elapsed_ms);

    if let Some(index) = args.iter().position(|a| a == "--json") {
        if let Some(path) = args.get(index + 1) {
            match serde_json::to_string_pretty(&report) {
                Ok(json) => match fs::write(path, json) {
                    Ok(()) => println!("JSON   : report saved to {path}"),
                    Err(err) => eprintln!("Could not save report: {err}"),
                },
                Err(err) => eprintln!("Could not create JSON: {err}"),
            }
        } else {
            eprintln!("Missing filename after --json");
        }
    }
}
