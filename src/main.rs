use clap::{Args, Parser, Subcommand};

/// A small CLI tool to manage services
#[derive(Parser, Debug)]
#[command(name = "debrouille")]
#[command(about = "Manage service templates and enable them", version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Create a new service
    New(NewCommand),
    /// Enable an existing service
    Enable(EnableCommand),
}

#[derive(Args, Debug)]
struct NewCommand {
    /// Create a timer unit instead of a service
    #[arg(long)]
    timer: bool,

    /// Optional name of the new service or timer
    name: Option<String>,
}

#[derive(Args, Debug)]
struct EnableCommand {
    /// Also start the service immediately
    #[arg(long)]
    now: bool,

    /// Name of the service to enable
    name: String,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::New(cmd) => handle_new(cmd),
        Commands::Enable(cmd) => handle_enable(cmd),
    }
}

fn handle_new(cmd: NewCommand) {
    let kind = if cmd.timer { "timer" } else { "service" };
    let name = cmd.name.unwrap_or_else(|| "<unnamed>".to_string());
    println!("Creating new {} named '{}'", kind, name);
    // TODO: implement logic
}

fn handle_enable(cmd: EnableCommand) {
    println!("Enabling service '{}'", cmd.name);
    if cmd.now {
        println!("Also starting service '{}'", cmd.name);
    }
    // TODO: implement logic
}
