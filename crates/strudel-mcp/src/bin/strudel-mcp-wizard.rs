use std::{
    collections::BTreeSet,
    env,
    error::Error,
    fs,
    io::{self, BufRead, IsTerminal, Write},
    path::{Path, PathBuf},
    process::Command,
};

use strudel_mcp::wizard::{Case, Tier, case_config, fixture, select, verdict_line};

/// ANSI palette mirroring `strdl-nvim/scripts/terminal-colors.sh`.
///
/// Machine-readable output (the JSONL handoff and generated fixtures) stays
/// plain; only human-facing terminal text is coloured.
struct Colors {
    bold: &'static str,
    dim: &'static str,
    red: &'static str,
    green: &'static str,
    yellow: &'static str,
    blue: &'static str,
    cyan: &'static str,
    reset: &'static str,
}

impl Colors {
    fn new() -> Self {
        let disabled = env_set("NO_COLOR") || env_set("STRDL_NO_COLOR");
        let forced = env::var("FORCE_COLOR")
            .map(|value| !value.is_empty() && value != "0")
            .unwrap_or(false);
        if disabled || (!forced && !io::stdout().is_terminal()) {
            return Self {
                bold: "",
                dim: "",
                red: "",
                green: "",
                yellow: "",
                blue: "",
                cyan: "",
                reset: "",
            };
        }
        Self {
            bold: "\x1b[1m",
            dim: "\x1b[2m",
            red: "\x1b[31m",
            green: "\x1b[32m",
            yellow: "\x1b[33m",
            blue: "\x1b[34m",
            cyan: "\x1b[36m",
            reset: "\x1b[0m",
        }
    }
}

fn env_set(name: &str) -> bool {
    env::var(name)
        .map(|value| !value.is_empty())
        .unwrap_or(false)
}

#[derive(Default)]
struct Options {
    run: bool,
    list: bool,
    no_launch: bool,
    tier: Option<Tier>,
    only: Vec<String>,
    resume: Option<PathBuf>,
    results: Option<PathBuf>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let options = parse_args(env::args().skip(1))?;
    let colors = Colors::new();
    if options.list {
        for case in select(options.tier, &options.only) {
            println!(
                "{}{}{} [{}]{} {}",
                colors.cyan,
                case.id,
                colors.reset,
                case.tier.as_str(),
                colors.yellow,
                case.title
            );
        }
        return Ok(());
    }
    if !options.run {
        println!("Nothing to do. Pass --run to start the wizard or --list to inspect cases.");
        return Ok(());
    }

    let results = options
        .results
        .unwrap_or_else(|| root().join("results.jsonl"));
    if let Some(parent) = results.parent() {
        fs::create_dir_all(parent)?;
    }
    let completed = options
        .resume
        .map(read_completed)
        .transpose()?
        .unwrap_or_default();
    let binary = current_binary()?;

    for case in select(options.tier, &options.only) {
        if completed.contains(case.id) {
            println!(
                "{}Skipping {}{} because a verdict already exists.",
                colors.yellow, case.id, colors.reset
            );
            continue;
        }
        if !run_case(&case, &binary, options.no_launch, &results, &colors)? {
            println!(
                "Quitting; recorded verdicts are preserved in {}{}{}",
                colors.cyan,
                results.display(),
                colors.reset
            );
            return Ok(());
        }
    }
    println!(
        "Wizard complete. Results: {}{}{}",
        colors.cyan,
        results.display(),
        colors.reset
    );
    Ok(())
}

fn parse_args(args: impl Iterator<Item = String>) -> Result<Options, Box<dyn Error>> {
    let mut options = Options::default();
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{}", HELP);
                std::process::exit(0);
            }
            "--run" => options.run = true,
            "--list" => options.list = true,
            "--no-launch" => options.no_launch = true,
            "--only" => {
                let value = next_value(&mut args, "--only")?;
                options.only.extend(value.split(',').map(str::to_owned));
            }
            "--tier" => {
                let value = next_value(&mut args, "--tier")?;
                options.tier =
                    Some(Tier::parse(&value).ok_or_else(|| format!("unknown tier: {value}"))?);
            }
            "--resume" => {
                options.resume = Some(PathBuf::from(next_value(&mut args, "--resume")?));
            }
            "--results" => {
                options.results = Some(PathBuf::from(next_value(&mut args, "--results")?));
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }
    Ok(options)
}

fn next_value(
    args: &mut impl Iterator<Item = String>,
    flag: &str,
) -> Result<String, Box<dyn Error>> {
    args.next()
        .ok_or_else(|| format!("{flag} needs a value").into())
}

const HELP: &str = "strudel-mcp-wizard — opt-in OpenCode compatibility wizard\n\n\
Usage:\n  strudel-mcp-wizard --run [flags]\n  strudel-mcp-wizard --list [--tier TIER] [--only ID]\n\n\
Flags:\n  --run            Start the interactive wizard\n  --list           List cases without launching anything\n  --only ID[,ID]   Run only the given case IDs\n  --tier TIER      baseline | core | stress\n  --resume PATH    Skip case IDs already recorded in PATH\n  --no-launch      Print steps but do not launch the command\n  --results PATH   JSONL handoff path (default: temp directory)\n  -h, --help       Show this help\n";

fn root() -> PathBuf {
    env::temp_dir().join("opencode").join("strudel-mcp-wizard")
}

fn current_binary() -> Result<PathBuf, Box<dyn Error>> {
    let exe = env::current_exe()?;
    let sibling = exe
        .parent()
        .ok_or("cannot find executable directory")?
        .join("strudel-mcp");
    if sibling.exists() {
        return Ok(sibling);
    }
    let fallback = PathBuf::from("target/debug/strudel-mcp");
    if fallback.exists() {
        return Ok(fallback);
    }
    Err(format!(
        "cannot find the strudel-mcp binary next to the wizard ({}) or at {}; build it first with `make check` or `make build-release`",
        sibling.display(),
        fallback.display()
    )
    .into())
}

fn read_completed(path: PathBuf) -> Result<BTreeSet<String>, Box<dyn Error>> {
    let mut completed = BTreeSet::new();
    let content = fs::read_to_string(&path)?;
    for (index, line) in content.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let value = serde_json::from_str::<serde_json::Value>(line).map_err(|error| {
            format!(
                "invalid verdict JSON on line {} of {}: {error}",
                index + 1,
                path.display()
            )
        })?;
        if let Some(id) = value["case_id"].as_str() {
            completed.insert(id.to_owned());
        }
    }
    Ok(completed)
}

fn run_case(
    case: &Case,
    binary: &Path,
    no_launch: bool,
    results: &Path,
    colors: &Colors,
) -> Result<bool, Box<dyn Error>> {
    let dir = root().join(case.id);
    fs::create_dir_all(&dir)?;
    let config = case_config(case, &binary.to_string_lossy());
    fs::write(dir.join("opencode.json"), &config)?;
    fs::write(dir.join("CASE.md"), fixture(case, &config))?;

    loop {
        print_details(case, "BEFORE LAUNCH", &dir, colors);
        if no_launch {
            println!(
                "{}Launch skipped (--no-launch). Run the steps yourself.{}",
                colors.yellow, colors.reset
            );
        } else {
            let status = Command::new("sh")
                .arg("-c")
                .arg(case.command)
                .current_dir(&dir)
                .status();
            match status {
                Ok(status) => println!(
                    "{}Command exited with {status}.{}",
                    colors.dim, colors.reset
                ),
                Err(error) => println!(
                    "{}Could not launch command: {error}{}",
                    colors.red, colors.reset
                ),
            }
        }
        print_details(case, "AFTER LAUNCH", &dir, colors);

        let verdict = prompt(
            "Verdict [p]ass [f]ail [s]kip [n]ote [r]elaunch [q]uit: ",
            colors,
        )?;
        match verdict.as_str() {
            "p" => {
                append_result(case, "pass", None, results, colors)?;
                return Ok(true);
            }
            "f" => {
                let reason = prompt("Short reason for FAIL: ", colors)?;
                append_result(case, "fail", Some(&reason), results, colors)?;
                return Ok(true);
            }
            "s" => {
                let reason = prompt("Environment limit for SKIP: ", colors)?;
                append_result(case, "skip", Some(&reason), results, colors)?;
                return Ok(true);
            }
            "n" => {
                let note = prompt("Note: ", colors)?;
                append_result(case, "note", Some(&note), results, colors)?;
                return Ok(true);
            }
            "r" => continue,
            "q" => return Ok(false),
            other => println!(
                "{}Unknown verdict: {other}. Use p, f, s, n, r, or q.{}",
                colors.red, colors.reset
            ),
        }
    }
}

fn print_details(case: &Case, phase: &str, dir: &Path, colors: &Colors) {
    println!(
        "\n{}{}=== {} — {} [{}] ==={}",
        colors.bold,
        colors.cyan,
        case.title,
        case.id,
        case.tier.as_str(),
        colors.reset
    );
    println!("{}Phase: {}{}", colors.blue, phase, colors.reset);
    println!("{}Fixture: {}{}", colors.dim, dir.display(), colors.reset);
    println!(
        "{}TASK — paste this into OpenCode:{}",
        colors.cyan, colors.reset
    );
    println!("  {}", case.task);
    println!("{}DO THESE STEPS:{}", colors.bold, colors.reset);
    for (index, step) in case.steps.iter().enumerate() {
        println!("  {}. {}", index + 1, step);
    }
    println!(
        "  {}. Compare what you saw with PASS WHEN and FAIL IF below.",
        case.steps.len() + 1
    );
    println!(
        "{}PASS WHEN:{} {}",
        colors.green, colors.reset, case.expected
    );
    println!("{}FAIL IF:{} {}", colors.red, colors.reset, case.fail_if);
    println!(
        "{}REPEATABLE COMMAND: {}{}",
        colors.dim, case.command, colors.reset
    );
}

fn prompt(label: &str, colors: &Colors) -> Result<String, Box<dyn Error>> {
    print!("{}{}{}", colors.cyan, label, colors.reset);
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().lock().read_line(&mut line)?;
    Ok(line.trim().to_owned())
}

fn status_label(status: &str, colors: &Colors) -> String {
    match status {
        "pass" => format!("{}PASS{}", colors.green, colors.reset),
        "fail" => format!("{}FAIL{}", colors.red, colors.reset),
        "skip" => format!("{}SKIP{}", colors.yellow, colors.reset),
        _ => format!("{}NOTE{}", colors.cyan, colors.reset),
    }
}

fn append_result(
    case: &Case,
    status: &str,
    note: Option<&str>,
    results: &Path,
    colors: &Colors,
) -> Result<(), Box<dyn Error>> {
    let output = Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "could not determine UTC timestamp: date exited with {} ({})",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    let timestamp = String::from_utf8(output.stdout)?.trim().to_owned();
    if timestamp.is_empty() {
        return Err("could not determine UTC timestamp: date returned empty output".into());
    }
    let line = verdict_line(case, status, note, &timestamp);
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(results)?;
    writeln!(file, "{line}")?;
    println!("Recorded {} {}", status_label(status, colors), line);
    Ok(())
}
