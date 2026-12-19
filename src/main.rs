// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! sigmaos-logrotate — log rotation policy and execution CLI.

use sigmaos_logrotate::{CompressionMethod, LogRule, LogrotateManager, RotationFrequency};
use std::path::PathBuf;
use std::process;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 2 && (args[1] == "--help" || args[1] == "-h") {
        println!("Usage: {} <command> [args]", args[0]);
        println!("Commands: add, remove, list, list-needing-rotation, rotate, rotate-all, set-frequency, set-compression, enable, disable, status, path");
        return Ok(());
    }
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands:");
        eprintln!("  add <id> <path> <rotate_count> <size_mb> - Add a log rotation rule");
        eprintln!("  remove <id> - Remove a rule");
        eprintln!("  list - List all rules");
        eprintln!("  list-needing-rotation - List rules needing rotation");
        eprintln!("  rotate <id> - Rotate a specific rule");
        eprintln!("  rotate-all - Rotate all rules needing rotation");
        eprintln!("  set-frequency <id> <freq> - Set rotation frequency");
        eprintln!("  set-compression <id> <method> - Set compression method");
        eprintln!("  enable - Enable logrotate");
        eprintln!("  disable - Disable logrotate");
        eprintln!("  status - Show logrotate status");
        eprintln!("  path - Show config path");
        process::exit(1);
    }

    let config_path = dirs::state_dir()
        .map(|p| p.join("sigmaos/logrotate.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/logrotate.json"));

    let mut manager = match LogrotateManager::new(config_path) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to initialize logrotate manager: {}", e);
            process::exit(1);
        }
    };

    let result = match args[1].as_str() {
        "add" => {
            if args.len() < 6 {
                eprintln!(
                    "Usage: {} add <id> <path> <rotate_count> <size_mb>",
                    args[0]
                );
                process::exit(1);
            }
            let rotate_count: u32 = args[4].parse().map_err(|_| {
                format!(
                    "invalid rotate_count '{}' (expected unsigned integer)",
                    args[4]
                )
            })?;
            let size_mb: u32 = args[5].parse().map_err(|_| {
                format!("invalid size_mb '{}' (expected unsigned integer)", args[5])
            })?;
            let rule = LogRule::new(args[2].clone(), args[3].clone(), rotate_count, size_mb)?;
            manager.add_rule(rule)?;
            manager.save()?;
            println!("Rule '{}' added successfully", args[2]);
            Ok(())
        }
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove <id>", args[0]);
                process::exit(1);
            }
            let removed = manager.remove_rule(&args[2])?;
            if removed {
                manager.save()?;
                println!("Rule removed successfully");
            } else {
                eprintln!("Rule not found");
                process::exit(1);
            }
            Ok(())
        }
        "list" => {
            let rules = manager.list_rules();
            println!("Log Rotation Rules: {}", rules.len());
            for rule in rules {
                println!(
                    "  {}: {} (rotate: {}, size: {}MB, freq: {})",
                    rule.id,
                    rule.path,
                    rule.rotate_count,
                    rule.size_mb,
                    rule.frequency.as_str()
                );
            }
            Ok(())
        }
        "list-needing-rotation" => {
            let rules = manager.list_rules_needing_rotation();
            println!("Rules needing rotation: {}", rules.len());
            for rule in rules {
                println!(
                    "  {}: {} (last rotated: {})",
                    rule.id,
                    rule.path,
                    rule.lastrotated
                        .map(|t| t.to_string())
                        .unwrap_or_else(|| "never".to_string())
                );
            }
            Ok(())
        }
        "rotate" => {
            if args.len() < 3 {
                eprintln!("Usage: {} rotate <id>", args[0]);
                process::exit(1);
            }
            let rotated = manager.rotate_rule(&args[2])?;
            if rotated {
                manager.save()?;
                println!("Rule rotated successfully");
            } else {
                eprintln!("Rule not found");
                process::exit(1);
            }
            Ok(())
        }
        "rotate-all" => {
            let rotated = manager.rotate_all()?;
            manager.save()?;
            println!("Rotated {} rules", rotated);
            Ok(())
        }
        "set-frequency" => {
            if args.len() < 4 {
                eprintln!("Usage: {} set-frequency <id> <freq>", args[0]);
                process::exit(1);
            }
            let frequency = RotationFrequency::parse(&args[3]);
            if let Some(rule) = manager.config.get_rule_mut(&args[2]) {
                rule.set_frequency(frequency);
                manager.save()?;
                println!("Frequency set successfully");
            } else {
                eprintln!("Rule not found");
                process::exit(1);
            }
            Ok(())
        }
        "set-compression" => {
            if args.len() < 4 {
                eprintln!("Usage: {} set-compression <id> <method>", args[0]);
                process::exit(1);
            }
            let compression = match args[3].as_str() {
                "none" => CompressionMethod::None,
                "gzip" => CompressionMethod::Gzip,
                "bzip2" => CompressionMethod::Bzip2,
                "xz" => CompressionMethod::Xz,
                "zstd" => CompressionMethod::Zstd,
                "lz4" => CompressionMethod::Lz4,
                _ => {
                    eprintln!("Invalid compression method");
                    process::exit(1);
                }
            };
            if let Some(rule) = manager.config.get_rule_mut(&args[2]) {
                rule.set_compression(compression);
                manager.save()?;
                println!("Compression method set successfully");
            } else {
                eprintln!("Rule not found");
                process::exit(1);
            }
            Ok(())
        }
        "enable" => {
            manager.enable();
            manager.save()?;
            println!("Logrotate enabled");
            Ok(())
        }
        "disable" => {
            manager.disable();
            manager.save()?;
            println!("Logrotate disabled");
            Ok(())
        }
        "status" => {
            println!("Logrotate Status:");
            println!("  Enabled: {}", manager.is_enabled());
            println!("  Total rules: {}", manager.list_rules().len());
            println!(
                "  Rules needing rotation: {}",
                manager.list_rules_needing_rotation().len()
            );
            Ok(())
        }
        "path" => {
            println!("{}", manager.config_path.display());
            Ok(())
        }
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    };

    result
}
