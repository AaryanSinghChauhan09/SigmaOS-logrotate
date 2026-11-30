use std::env; use std::fs; use std::path::PathBuf;
fn state_path() -> PathBuf { dirs::state_dir().map(|p| p.join("sigmaos/logrotate.json")).unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/logrotate.json")) }
fn load() -> sigmaos_logrotate::LogrotateConfig {
    let path = state_path();
    if path.exists() { sigmaos_logrotate::LogrotateConfig::from_json(&fs::read_to_string(&path).unwrap()).unwrap_or_else(|_| sigmaos_logrotate::LogrotateConfig::new()) }
    else { sigmaos_logrotate::LogrotateConfig::new() }
}
fn save(cfg: &sigmaos_logrotate::LogrotateConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() { eprintln!("usage: sigmaos-logrotate <command>\ncommands: add list remove rotate path"); return Ok(()); }
    match args[0].as_str() {
        "add" => {
            if args.len() < 5 { return Err("usage: sigmaos-logrotate add <id> <path> <rotate_count> <size_mb>".into()); }
            let mut cfg = load();
            cfg.add_rule(sigmaos_logrotate::LogRule { id: args[1].clone(), path: args[2].clone(), rotate_count: args[3].parse()?, size_mb: args[4].parse()? })?;
            save(&cfg)?;
            println!("rule '{}' added", args[1]);
        }
        "list" => { for rule in load().list_rules() { println!("{}: {} (rotate: {}, size: {}MB)", rule.id, rule.path, rule.rotate_count, rule.size_mb); } }
        "remove" => {
            if args.len() != 2 { return Err("usage: sigmaos-logrotate remove <id>".into()); }
            let mut cfg = load();
            cfg.rules.remove(&args[1]);
            save(&cfg)?;
            println!("rule '{}' removed", args[1]);
        }
        "rotate" => { println!("logrotate: would rotate all configured logs"); }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
