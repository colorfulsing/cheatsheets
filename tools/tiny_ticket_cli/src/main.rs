mod backend;
mod cli;
mod config;
mod error;
mod id;
mod ticket;

fn main() {
    std::process::exit(cli::run());
}
