mod time;
mod zones;

use std::env;
use std::process;
use time::{format_local, format_offset, parse_instant};

const USAGE: &str = "usage: tzoff <zone> --at <YYYY-MM-DDTHH:MM[:SS]Z>\n       tzoff --list";

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(text) => println!("{text}"),
        Err(message) => {
            eprintln!("tzoff: {message}");
            eprintln!("{USAGE}");
            process::exit(2);
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        return Err("missing zone".into());
    }
    if args[0] == "--list" {
        return Ok(zones::all().iter().map(|z| z.name).collect::<Vec<_>>().join("\n"));
    }
    let zone = zones::find(&args[0]).ok_or_else(|| format!("unknown zone '{}'", args[0]))?;
    let instant = parse_at(args)?;
    let offset = zone.offset_at(instant);
    Ok(format!("{}  {}  {}  {}", zone.name, format_offset(offset), zone.abbr_at(instant), format_local(instant, offset)))
}

fn parse_at(args: &[String]) -> Result<i64, String> {
    let mut at: Option<&str> = None;
    let mut i = 1;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--at" {
            i += 1;
            at = Some(args.get(i).ok_or("--at needs a value")?.as_str());
        } else if let Some(value) = arg.strip_prefix("--at=") {
            at = Some(value);
        } else {
            return Err(format!("unexpected argument '{arg}'"));
        }
        i += 1;
    }
    parse_instant(at.ok_or("--at is required")?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_is_in_definition_order() {
        let out = run(&["--list".to_string()]).unwrap();
        assert!(out.starts_with("Europe/Berlin\n"));
        assert!(out.contains("UTC"));
    }

    #[test]
    fn missing_at_is_rejected() {
        let args = vec!["Europe/Berlin".to_string()];
        assert_eq!(run(&args), Err("--at is required".to_string()));
    }

    #[test]
    fn unknown_zone_is_rejected() {
        let args = vec!["Mars/Olympus".to_string(), "--at".to_string(), "2024-01-01T00:00Z".to_string()];
        assert!(run(&args).is_err());
    }
}
