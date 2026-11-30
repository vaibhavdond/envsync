mod dashboard;
mod fix;
mod report;

use std::{
    error::Error,
    fs::{self, OpenOptions},
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use anstyle::{AnsiColor, Style};
use clap::{builder::styling::Styles, CommandFactory, Parser, Subcommand, ValueEnum};
use clap_complete::Shell;
use envsync_config::{Color, EnvSpec, OutputFormat, Verbosity};
use envsync_core::{scan, Differ};
use indicatif::{ProgressBar, ProgressDrawTarget};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Parser)]
#[command(name = "envsync", version, about = "Check and repair development environment drift", styles = help_styles())]
struct Cli {
    #[arg(long, global = true, default_value = "envsync.toml")]
    config: PathBuf,
    #[arg(long, global = true)]
    verbose: bool,
    #[arg(long, global = true, value_enum)]
    color: Option<ColorArg>,
    #[arg(long, global = true, value_enum)]
    format: Option<FormatArg>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compare the declared and observed environments.
    Check,
    /// Preview or apply supported fixes.
    Apply {
        #[arg(long)]
        dry_run: bool,
    },
    /// Write an example envsync.toml.
    Init,
    /// Show EnvSync self-diagnostics.
    Doctor,
    /// Show environment drift in an interactive table.
    Dashboard,
    /// Generate completions for a shell.
    Completions { shell: Shell },
    /// Print the configuration JSON Schema.
    Schema,
}

#[derive(Clone, Copy, ValueEnum)]
enum ColorArg {
    Auto,
    Always,
    Never,
}

#[derive(Clone, Copy, ValueEnum)]
enum FormatArg {
    Human,
    Json,
    Sarif,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("envsync: {error}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> Result<u8> {
    match cli.command {
        Commands::Init => {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&cli.config)?;
            file.write_all(include_bytes!("default-envsync.toml"))?;
            println!("Created {}", cli.config.display());
            return Ok(0);
        }
        Commands::Doctor => {
            println!(
                "EnvSync {} · self-diagnostics are planned.",
                env!("CARGO_PKG_VERSION")
            );
            return Ok(0);
        }
        Commands::Completions { shell } => {
            clap_complete::generate(shell, &mut Cli::command(), "envsync", &mut io::stdout());
            return Ok(0);
        }
        Commands::Schema => {
            println!("{}", serde_json::to_string_pretty(&EnvSpec::json_schema())?);
            return Ok(0);
        }
        _ => {}
    }

    let spec = EnvSpec::from_file(&cli.config)?;
    let config = fs::canonicalize(&cli.config)?;
    let root = config
        .parent()
        .ok_or("configuration must be inside a directory")?;
    let format = match cli.format {
        Some(FormatArg::Human) => OutputFormat::Human,
        Some(FormatArg::Json) => OutputFormat::Json,
        Some(FormatArg::Sarif) => OutputFormat::Sarif,
        None => spec.output.format,
    };
    let color = match cli.color {
        Some(ColorArg::Auto) => Color::Auto,
        Some(ColorArg::Always) => Color::Always,
        Some(ColorArg::Never) => Color::Never,
        None => spec.output.color,
    };
    match color {
        Color::Always => colored::control::set_override(true),
        Color::Never => colored::control::set_override(false),
        Color::Auto => {}
    }
    let progress = ProgressBar::new_spinner();
    if format != OutputFormat::Human
        || spec.output.verbosity == Verbosity::Quiet
        || !matches!(cli.command, Commands::Check | Commands::Dashboard)
        || !io::stderr().is_terminal()
    {
        progress.set_draw_target(ProgressDrawTarget::hidden());
    }
    progress.set_message("Checking environment");
    progress.enable_steady_tick(std::time::Duration::from_millis(100));
    let observation = scan(&spec, root);
    progress.finish_and_clear();
    let observation = observation?;
    if cli.verbose || spec.output.verbosity == Verbosity::Verbose {
        for message in &observation.diagnostics {
            eprintln!("{message}");
        }
    }
    let diff = Differ::diff(&spec, &observation.actual);
    match cli.command {
        Commands::Check => {
            report::print(&diff, format, &cli.config)?;
            Ok(u8::from(diff.has_errors()))
        }
        Commands::Apply { dry_run } => {
            let plan = fix::Plan::new(&spec, &observation.actual, &diff);
            if dry_run {
                print!("{}\n{}", plan.sh(), plan.powershell());
                return Ok(0);
            }
            if !diff.has_errors() {
                println!("Environment matches the specification.");
                return Ok(0);
            }
            print!("{}", plan.sh());
            if !plan.has_commands() {
                return Ok(1);
            }
            eprint!("Apply these fixes? [y/N] ");
            io::stderr().flush()?;
            let mut answer = String::new();
            io::stdin().read_line(&mut answer)?;
            if !matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
                eprintln!("Apply cancelled.");
                return Ok(1);
            }
            plan.execute_sh(root)?;
            let remaining = Differ::diff(&spec, &scan(&spec, root)?.actual);
            report::print(&remaining, format, &cli.config)?;
            Ok(u8::from(remaining.has_errors()))
        }
        Commands::Dashboard => {
            dashboard::show(&diff)?;
            Ok(0)
        }
        _ => unreachable!("commands that do not read config return before scanning"),
    }
}

fn help_styles() -> Styles {
    let heading = Style::new().fg_color(Some(AnsiColor::Cyan.into())).bold();
    Styles::styled()
        .header(heading)
        .usage(heading)
        .literal(Style::new().fg_color(Some(AnsiColor::Green.into())))
}

fn printable(text: &str) -> String {
    text.chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect()
}

fn sarif_path(path: &Path) -> String {
    // GitHub anchors findings to paths relative to the checked-out workspace.
    let cwd = std::env::current_dir().ok();
    let path = cwd
        .as_ref()
        .and_then(|cwd| path.strip_prefix(cwd).ok())
        .unwrap_or(path);
    let mut uri = String::new();
    let normalized = path.to_string_lossy().replace('\\', "/");
    for byte in normalized.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-' | b'.' | b'_' | b'~') {
            uri.push(char::from(byte));
        } else {
            use std::fmt::Write as _;
            let _ = write!(uri, "%{byte:02X}");
        }
    }
    uri
}
