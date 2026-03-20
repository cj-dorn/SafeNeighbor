pub mod ipc;
pub mod models;

use clap::{Parser, parser};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct ProgramArgs {
    #[arg(long)]
    pub zmq_source: String,

    #[arg(long)]
    pub database: String,

    #[arg(long)]
    pub collection: String,
}

fn main() {
    let args = ProgramArgs::parse();
}
