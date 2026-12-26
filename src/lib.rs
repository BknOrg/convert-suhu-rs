mod converter;
use converter::{Riwayat, Unit, convert};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "unitconv",
    version = "1.0",
    about = "Aplikasi konverter suhu dan panjang."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Convert {
        #[arg(long)]
        from: Unit,

        #[arg(long)]
        to: Unit,

        #[arg(long)]
        value: f64,
    },
    List,
    History,
}

pub fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::Convert { from, to, value } => {
            let result = convert(value, from, to).context("Gagal")?;

            println!(
                "{:.1} {} = {:.1} {}",
                value,
                from.symbol(),
                result,
                to.symbol()
            );

            let mut history = Riwayat::load().unwrap_or_default();
            history
                .add(value, from, result, to)
                .context("gagal menyimpan riwayat")?;
        }
        Commands::List => {
            println!("--- Satuan Suhu ---");
            println!("1. Celsius \n2. Fahrenheit \n3. Kelvin");
            println!("--- Satuan Panjang ---");
            println!("1. Cm \n2. Km \n3. Inch");
        }
        Commands::History => {
            let history = Riwayat::load().unwrap_or_default();
            history.print();
        }
    }
    Ok(())
}
