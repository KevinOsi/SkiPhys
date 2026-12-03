//! `skiphys`: run the turn model from the command line.
//!
//! ```text
//! skiphys [--speed KMH] [--slope DEG] [--sidecut M] [--edge DEG] [--turns N]
//!         [--mu X] [--mass KG] [--csv FILE] [--every N] [--channels]
//! ```

use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::ExitCode;

use sp_model::channels::{write_csv, CHANNELS};
use sp_model::{deg, simulate_run, Params};

const USAGE: &str = "usage: skiphys [--speed KMH] [--slope DEG] [--sidecut M] [--edge DEG] \
[--turns N] [--mu X] [--mass KG] [--csv FILE] [--every N] [--channels]";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("{msg}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut p = Params::default();
    let mut turns = 4;
    let mut csv: Option<String> = None;
    let mut every = 5;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        if flag == "--channels" {
            for c in CHANNELS {
                println!(
                    "{:<16} {:<6} {:<15} {} [{}]",
                    c.key,
                    c.unit,
                    c.evidence.name(),
                    c.description,
                    c.source
                );
            }
            return Ok(());
        }
        if flag == "-h" || flag == "--help" {
            println!("{USAGE}");
            return Ok(());
        }
        let value = args
            .next()
            .ok_or_else(|| format!("{flag} needs a value\n{USAGE}"))?;
        let num = || {
            value
                .parse::<f64>()
                .map_err(|_| format!("{flag}: not a number: {value}"))
        };
        match flag.as_str() {
            "--speed" => p.speed = num()? / 3.6,
            "--slope" => p.slope = deg(num()?),
            "--sidecut" => p.sidecut_radius = num()?,
            "--edge" => p.peak_edge = deg(num()?),
            "--mu" => p.mu = num()?,
            "--mass" => p.mass = num()?,
            "--turns" => turns = num()? as usize,
            "--every" => every = num()? as usize,
            "--csv" => csv = Some(value),
            _ => return Err(format!("unknown option {flag}\n{USAGE}")),
        }
    }

    let run = simulate_run(&p, turns).map_err(|e| e.explain())?;
    let s = &run.summary;
    println!(
        "Inputs: {:.0} km/h average, slope {:.0}°, sidecut {:.1} m, peak edge {:.0}°",
        p.speed * 3.6,
        p.slope.to_degrees(),
        p.sidecut_radius,
        p.peak_edge.to_degrees()
    );
    println!("Turn shape that holds this speed:");
    println!(
        "  edge change at {:.0}° from the fall line, {:.1} km/h",
        s.edge_change_heading.to_degrees(),
        s.edge_change_speed * 3.6
    );
    println!(
        "  edges release at {:.0}° past the fall line",
        s.release_heading.to_degrees()
    );
    println!(
        "  one turn: {:.2} s, {:.1} m of track, {:.1} m down the fall line, {:.1} m wide, tightest radius {:.1} m",
        s.turn_duration, s.turn_track_length, s.turn_drop_along_fall_line, s.turn_width, s.min_radius
    );
    println!("Loads:");
    println!(
        "  peak {:.2} g at {:.0}° {} the fall line; peak lean {:.0}°; least angulation {:.1}°",
        s.peak_g,
        s.peak_g_heading.abs().to_degrees(),
        if s.peak_g_heading >= 0.0 {
            "past"
        } else {
            "before"
        },
        s.peak_lean.to_degrees(),
        s.min_angulation.to_degrees()
    );
    let phases: Vec<String> = s
        .phase_share
        .iter()
        .map(|(ph, f)| format!("{} {:.0}%", ph.name(), f * 100.0))
        .collect();
    println!("  phases: {}", phases.join(", "));
    println!("Limits:");
    println!(
        "  clean-carve speed limit for this ski and slope: {:.1} km/h",
        s.carving_speed_limit * 3.6
    );
    match s.pure_carve_edge_at_fall_line {
        Some(e) => println!(
            "  a stacked skier needs {:.0}° of edge at the fall line at this speed",
            e.to_degrees()
        ),
        None => println!("  no edge angle gives a stacked pure carve at this speed"),
    }
    if s.warnings.is_empty() {
        println!("No warnings.");
    }
    for w in &s.warnings {
        println!("WARNING: {}", w.explain());
    }

    if let Some(path) = csv {
        let file = File::create(&path).map_err(|e| format!("{path}: {e}"))?;
        let mut out = BufWriter::new(file);
        write_csv(&run, &mut out, every).map_err(|e| e.to_string())?;
        out.flush().map_err(|e| e.to_string())?;
        println!(
            "Wrote {} ({} samples, every {every}th)",
            path,
            run.samples.len()
        );
    }
    Ok(())
}
