use focus_rules::{LocalMoment, PolicyBundle};
use std::env;
use std::fs;
use std::process;

fn print_usage() {
    eprintln!("FOCUSFORGE CLI (local rule evaluator & filter exporter)");
    eprintln!("Usage:");
    eprintln!("  focusforge-cli init-policy <output.json>");
    eprintln!("  focusforge-cli validate <policy.json>");
    eprintln!("  focusforge-cli eval-url <policy.json> <url> <weekday 0-6> <minute 0-1439>");
    eprintln!("  focusforge-cli eval-app <policy.json> <package> <weekday 0-6> <minute 0-1439>");
    eprintln!("  focusforge-cli export-hosts <policy.json>");
    eprintln!("  focusforge-cli export-dnsmasq <policy.json>");
}

fn load_policy(path: &str) -> PolicyBundle {
    let raw = fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("Failed to read policy '{}': {}", path, e);
        process::exit(1);
    });
    let policy: PolicyBundle = serde_json::from_str(&raw).unwrap_or_else(|e| {
        eprintln!("Invalid policy JSON '{}': {}", path, e);
        process::exit(1);
    });
    if let Err(err) = policy.validate() {
        eprintln!("Policy validation failed: {}", err);
        process::exit(1);
    }
    policy
}

fn parse_moment(weekday_str: &str, minute_str: &str) -> LocalMoment {
    let weekday: u8 = weekday_str.parse().unwrap_or_else(|_| {
        eprintln!("Invalid weekday '{}': expected 0..6 (Mon..Sun)", weekday_str);
        process::exit(2);
    });
    let minute_of_day: u16 = minute_str.parse().unwrap_or_else(|_| {
        eprintln!("Invalid minute '{}': expected 0..1439", minute_str);
        process::exit(2);
    });
    LocalMoment {
        weekday,
        minute_of_day,
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let Some(cmd) = args.get(1).map(String::as_str) else {
        print_usage();
        process::exit(2);
    };

    match cmd {
        "init-policy" => {
            let Some(out) = args.get(2) else {
                print_usage();
                process::exit(2);
            };
            let json = serde_json::to_string_pretty(&PolicyBundle::default_policy())
                .expect("serialize default policy");
            fs::write(out, format!("{}\n", json)).unwrap_or_else(|e| {
                eprintln!("Failed to write '{}': {}", out, e);
                process::exit(1);
            });
            println!("Wrote default policy to {}", out);
        }
        "validate" => {
            let Some(path) = args.get(2) else {
                print_usage();
                process::exit(2);
            };
            let policy = load_policy(path);
            println!("Policy valid ({} rules)", policy.rules.len());
        }
        "eval-url" => {
            if args.len() < 6 {
                print_usage();
                process::exit(2);
            }
            let policy = load_policy(&args[2]);
            let moment = parse_moment(&args[4], &args[5]);
            let result = policy.evaluate_url(&args[3], moment);
            println!("{}", serde_json::to_string_pretty(&result).expect("serialize result"));
        }
        "eval-app" => {
            if args.len() < 6 {
                print_usage();
                process::exit(2);
            }
            let policy = load_policy(&args[2]);
            let moment = parse_moment(&args[4], &args[5]);
            let result = policy.evaluate_app_package(&args[3], moment);
            println!("{}", serde_json::to_string_pretty(&result).expect("serialize result"));
        }
        "export-hosts" => {
            let Some(path) = args.get(2) else {
                print_usage();
                process::exit(2);
            };
            let policy = load_policy(path);
            println!("{}", policy.export_hosts_block());
        }
        "export-dnsmasq" => {
            let Some(path) = args.get(2) else {
                print_usage();
                process::exit(2);
            };
            let policy = load_policy(path);
            println!("{}", policy.export_dnsmasq());
        }
        _ => {
            print_usage();
            process::exit(2);
        }
    }
}
