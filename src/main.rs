// SPDX-License-Identifier: BUSL-1.1
// Copyright 2024-2026 Michael Pozhidaev <msp@luwrain.org>

mod config;

use std::env;
use std::path::Path;
use std::process;

use config::ServiceConfig;

fn main()
{
    let config = load_config();

    println!("GuideCraft service started");
    println!("Registry segment: {}", config.registry.segment_name);
    println!("Buses:");

    for bus in &config.buses
    {
        println!(
            "  {}: message_len_limit={}, max_messages={}",
            bus.name, bus.message_len_limit, bus.max_messages
        );
    }
}

fn load_config() -> ServiceConfig
{
    let mut args = env::args();
    let _program = args.next();

    match args.next()
    {
        Some(path) =>
        {
            match ServiceConfig::load(Path::new(&path))
            {
                Ok(config) => config,
                Err(err) =>
                {
                    eprintln!("Failed to load configuration from {}: {}", path, err);
                    process::exit(1);
                }
            }
        }
        None => ServiceConfig::default(),
    }
}

