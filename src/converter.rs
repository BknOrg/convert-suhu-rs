use anyhow::{Ok, Result, bail};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, ValueEnum)]
pub enum Unit {
    Celsius,
    Fahrenheit,
    Kelvin,
    //-----
    Cm,
    Km,
    Inch,
}

#[derive(Debug, PartialEq)]
pub enum TipeUnit {
    Temperatur,
    Panjang,
}

impl Unit {
    pub fn symbol(&self) -> &str {
        match self {
            Unit::Celsius => "C",
            Unit::Fahrenheit => "F",
            Unit::Kelvin => "K",
            //-----
            Unit::Cm => "cm",
            Unit::Km => "km",
            Unit::Inch => "Inch",
        }
    }

    pub fn tipe_unit(&self) -> TipeUnit {
        match self {
            Unit::Celsius | Unit::Fahrenheit | Unit::Kelvin => TipeUnit::Temperatur,
            Unit::Cm | Unit::Km | Unit::Inch => TipeUnit::Panjang,
        }
    }
}

pub fn convert(value: f64, from: Unit, to: Unit) -> Result<f64> {
    if from.tipe_unit() != to.tipe_unit() {
        bail!("Gagal mengkonfersi");
    }

    if from == to {
        return Ok(value);
    }

    match from.tipe_unit() {
        TipeUnit::Temperatur => convert_temperatur(value, from, to),
        TipeUnit::Panjang => convert_panjang(value, from, to),
    }
}

fn convert_temperatur(value: f64, from: Unit, to: Unit) -> Result<f64> {
    let celsius = match from {
        Unit::Celsius => value,
        Unit::Fahrenheit => (value - 32.0) * 5.0 / 9.0,
        Unit::Kelvin => value - 273.15,
        _ => unreachable!(),
    };

    Ok(match to {
        Unit::Celsius => celsius,
        Unit::Fahrenheit => (celsius * 9.0 / 5.0) + 32.0,
        Unit::Kelvin => celsius + 273.15,
        _ => unreachable!(),
    })
}

fn convert_panjang(value: f64, from: Unit, to: Unit) -> Result<f64> {
    let cm = match from {
        Unit::Cm => value,
        Unit::Km => value * 100000.0,
        Unit::Inch => value * 2.54,
        _ => unreachable!(),
    };

    Ok(match to {
        Unit::Cm => cm,
        Unit::Km => cm / 100000.0,
        Unit::Inch => cm / 2.54,
        _ => unreachable!(),
    })
}

//----RIWAYAT----

#[derive(Serialize, Deserialize)]
pub struct EntriRiwayat {
    value: f64,
    from: Unit,
    to: Unit,
    result: f64,
}

#[derive(Default)]
pub struct Riwayat {
    entri: Vec<EntriRiwayat>,
}

impl Riwayat {
    const FILE_PATH: &'static str = "conversion.json";

    pub fn load() -> Result<Self> {
        if !Path::new(Self::FILE_PATH).exists() {
            return Ok(Self::default());
        }

        let data = fs::read_to_string(Self::FILE_PATH)?;
        let entri = serde_json::from_str(&data)?;
        Ok(Self { entri })
    }

    pub fn add(&mut self, value: f64, from: Unit, result: f64, to: Unit) -> Result<()> {
        let entries = EntriRiwayat {
            value,
            from,
            result,
            to,
        };
        self.entri.push(entries);
        self.save()
    }

    fn save(&self) -> Result<()> {
        let data = serde_json::to_string_pretty(&self.entri)?;
        fs::write(Self::FILE_PATH, data)?;
        Ok(())
    }

    pub fn print(&self) {
        if self.entri.is_empty() {
            println!("Belum ada riwayat konversi");
            return;
        }
        println!("Riwayat:");
        for (i, e) in self.entri.iter().enumerate() {
            println!(
                "{}. {:.2} {} = {:.2} {}",
                i + 1,
                e.value,
                e.from.symbol(),
                e.result,
                e.to.symbol()
            );
        }
    }
}
