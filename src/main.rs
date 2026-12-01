#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use clap::builder::styling::{Ansi256Color, Color, RgbColor, Style, Styles};
use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::Shell;
use dogit::theme::{self, ColorDepth, Role};

#[derive(Parser)]
#[command(version, about = "A Git Workbench", styles = styles(), max_term_width = 100)]
struct Cli {
    #[arg(short = 'C', long, global = true, default_value = ".")]
    directory: PathBuf,
    #[arg(long, global = true)]
    no_mouse: bool,
    #[command(subcommand)]
    command: Option<Start>,
    #[arg(
        long,
        value_name = "SHELL",
        exclusive = true,
        help = "Generate shell completions"
    )]
    completions: Option<Shell>,
}

#[derive(Subcommand)]
enum Start {
    Log,
    Compare { left: String, right: String },
}

fn styles() -> Styles {
    let depth = ColorDepth::detect();
    let paint = |role: Role| {
        Style::new().fg_color(Some(match role.color().at_depth(depth) {
            theme::Color::Ansi(index) => Ansi256Color(index)
                .into_ansi()
                .map_or(Color::Ansi256(Ansi256Color(index)), Color::Ansi),
            theme::Color::Rgb(red, green, blue) => Color::Rgb(RgbColor(red, green, blue)),
        }))
    };
    Styles::styled()
        .header(paint(Role::Accent).bold())
        .usage(paint(Role::Accent).bold())
        .literal(paint(Role::Plain).bold())
        .placeholder(paint(Role::Muted))
        .error(paint(Role::Danger).bold())
        .valid(paint(Role::Success))
        .invalid(paint(Role::Warning))
        .context(paint(Role::Muted))
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Some(shell) = cli.completions {
        clap_complete::generate(shell, &mut Cli::command(), "dogit", &mut std::io::stdout());
        return ExitCode::SUCCESS;
    }
    let start = match cli.command {
        Some(Start::Log) => dogit::app::Start::History,
        Some(Start::Compare { left, right }) => dogit::app::Start::Compare(left, right),
        None => dogit::app::Start::Changes,
    };
    match dogit::app::run(&cli.directory, start, !cli.no_mouse) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("dogit: {message}");
            ExitCode::FAILURE
        }
    }
}
