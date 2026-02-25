use clap::{Parser, Subcommand};   
mod service;
mod storage;
mod models;


#[derive(Parser)]
#[command(name="todo", about="CLI para tarefas do dia a dia")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add {
        name: String
    },
    List,
    Done {
        id: u32
    }
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Add { name } => {
            service::new(name);
        },
        Commands::List => {
            service::list();
        }
        Commands::Done { id } => {
            service::done(id);
        }
    }
}