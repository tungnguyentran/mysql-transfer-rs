mod cli;
mod render;

use clap::Parser;
use std::collections::HashMap;
use transfer_core::schema::get_tables;
use transfer_core::{connect, open_tunnel, run_diff, run_inspect, run_transfer, EventSink, TransferConfig};

#[tokio::main]
async fn main() {
    let parsed = cli::Cli::parse();
    match parsed.command {
        cli::Command::Transfer(a) => run_pipeline(a, true, true).await,
        cli::Command::Schema(a) => run_pipeline(a, true, false).await,
        cli::Command::Data(a) => run_pipeline(a, false, true).await,
        cli::Command::Inspect(c) => {
            let cfg = cli::build_config(c.config_path(), &c.to_overrides());
            match run_inspect(&cfg).await {
                Ok(insp) => render::print_inspection(&insp),
                Err(e) => fail(e),
            }
        }
        cli::Command::Diff(c) => {
            let cfg = cli::build_config(c.config_path(), &c.to_overrides());
            match run_diff(&cfg).await {
                Ok(d) => render::print_diff(&d),
                Err(e) => fail(e),
            }
        }
    }
}

fn fail(e: transfer_core::TransferError) -> ! {
    eprintln!("Error: {e}");
    std::process::exit(1);
}

async fn run_pipeline(args: cli::TransferArgs, schema: bool, data: bool) {
    let ov = args.to_overrides();
    let mut cfg = cli::build_config(args.common.config_path(), &ov);

    if args.select {
        cfg.tables = interactive_select(&cfg).await;
    }

    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let sink = EventSink::new(tx);
    let renderer = tokio::spawn(render::render_events(rx));

    let result = run_transfer(&cfg, schema, data, &sink).await;
    drop(sink); // closing the channel lets the renderer finish
    let _ = renderer.await;

    if let Err(e) = result {
        fail(e);
    }
}

async fn interactive_select(cfg: &TransferConfig) -> Vec<String> {
    let tunnel = open_tunnel(&cfg.source).await.unwrap_or_else(|e| fail(e));
    let addr = tunnel.as_ref().map(|t| t.local_addr());
    let mut conn = connect(&cfg.source, addr).await.unwrap_or_else(|e| fail(e));
    let tables = get_tables(&mut conn).await.unwrap_or_else(|e| fail(e));
    conn.disconnect().await.ok();

    if tables.is_empty() {
        eprintln!("No tables found in source database.");
        std::process::exit(1);
    }

    let mut label_to_name: HashMap<String, String> = HashMap::new();
    let mut labels: Vec<String> = Vec::with_capacity(tables.len());
    for t in &tables {
        let label = format!("{}  ({} rows, {:.2} MB)", t.name, t.rows, t.size_mb);
        label_to_name.insert(label.clone(), t.name.clone());
        labels.push(label);
    }

    let selected = tokio::task::spawn_blocking(move || {
        inquire::MultiSelect::new("Select tables to transfer:", labels).prompt()
    })
    .await
    .expect("select task");

    match selected {
        Ok(sel) if !sel.is_empty() => {
            println!("  Selected {} table(s).", sel.len());
            sel.into_iter().map(|l| label_to_name[&l].clone()).collect()
        }
        Ok(_) => {
            eprintln!("No tables selected. Aborting.");
            std::process::exit(0);
        }
        Err(_) => {
            eprintln!("Selection cancelled.");
            std::process::exit(0);
        }
    }
}
