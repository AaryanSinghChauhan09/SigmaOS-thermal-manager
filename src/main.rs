use sigmaos_thermal_manager::{
    CoolingDevice, Fan, FanCurve, FanCurvePoint, FanMode, ThermalManager, ThermalZone,
};
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/thermal-manager.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/thermal-manager.json"))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands: add-zone, add-fan, list-zones, list-fans, set-fan-mode, set-fan-curve, update-temp, path");
        process::exit(1);
    }

    let mut mgr = ThermalManager::new(state_path())?;

    match args[1].as_str() {
        "add-zone" => {
            if args.len() < 4 {
                eprintln!("Usage: {} add-zone <id> <name> <critical>", args[0]);
                process::exit(1);
            }
            let zone = ThermalZone {
                id: args[2].clone(),
                name: args[3].clone(),
                temperature: 0,
                critical_temp: args[4].parse().unwrap_or(90),
                passive_temp: 60,
                active_temp: 70,
                fans: vec![],
            };
            mgr.add_zone(zone);
            mgr.save()?;
            println!("Zone added");
        }
        "add-fan" => {
            if args.len() < 4 {
                eprintln!("Usage: {} add-fan <id> <name> <zone>", args[0]);
                process::exit(1);
            }
            let fan = Fan {
                id: args[2].clone(),
                name: args[3].clone(),
                mode: FanMode::Auto,
                speed_rpm: 0,
                curve: None,
                device_type: CoolingDevice::Fan,
            };
            mgr.add_fan(fan);
            if let Some(zone) = mgr.zones.get_mut(&args[4]) {
                zone.fans.push(args[2].clone());
            }
            mgr.save()?;
            println!("Fan added");
        }
        "list-zones" => {
            for z in mgr.zones.values() {
                println!(
                    "{} {} - {}C (critical: {}C)",
                    z.id, z.name, z.temperature, z.critical_temp
                );
            }
        }
        "list-fans" => {
            for f in mgr.fans.values() {
                println!("{} {} - {:?} - {} RPM", f.id, f.name, f.mode, f.speed_rpm);
            }
        }
        "set-fan-mode" => {
            if args.len() < 4 {
                eprintln!("Usage: {} set-fan-mode <id> <mode>", args[0]);
                process::exit(1);
            }
            let mode = match args[3].as_str() {
                "auto" => FanMode::Auto,
                "max" => FanMode::Max,
                _ => FanMode::Fixed(args[3].parse().unwrap_or(50)),
            };
            mgr.set_fan_mode(&args[2], mode)?;
            mgr.save()?;
            println!("Fan mode set");
        }
        "update-temp" => {
            if args.len() < 4 {
                eprintln!("Usage: {} update-temp <zone> <temp>", args[0]);
                process::exit(1);
            }
            mgr.update_temperature(&args[2], args[3].parse()?)?;
            mgr.save()?;
            println!("Temperature updated");
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
