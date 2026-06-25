//! Terminal rendering: progress bars and result tables.

#![allow(dead_code)]

use comfy_table::{Cell, Table};
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::collections::HashMap;
use transfer_core::transfer::{Inspection, SchemaDiff};
use transfer_core::{Level, TransferEvent, TransferSummary};

pub fn diff_status(in_src: bool, in_dst: bool) -> &'static str {
    match (in_src, in_dst) {
        (true, true) => "Synced",
        (true, false) => "Missing at dest",
        _ => "Extra at dest",
    }
}

pub async fn render_events(mut rx: tokio::sync::mpsc::UnboundedReceiver<TransferEvent>) {
    let mp = MultiProgress::new();
    let style = ProgressStyle::with_template(
        "{spinner} {msg:<28} [{bar:30}] {pos}/{len} • {elapsed} • ETA {eta}",
    )
    .unwrap()
    .progress_chars("=>-");
    let mut bars: HashMap<String, ProgressBar> = HashMap::new();

    while let Some(ev) = rx.recv().await {
        match ev {
            TransferEvent::Phase(p) => {
                let _ = mp.println(format!("▶ {p}"));
            }
            TransferEvent::TableCounted { table, rows } => {
                let pb = mp.add(ProgressBar::new(rows));
                pb.set_style(style.clone());
                pb.set_message(table.clone());
                bars.insert(table, pb);
            }
            TransferEvent::TableStarted { .. } => {}
            TransferEvent::ChunkInserted { table, rows } => {
                if let Some(pb) = bars.get(&table) {
                    pb.inc(rows);
                }
            }
            TransferEvent::TableCompleted(stats) => {
                if let Some(pb) = bars.get(&stats.table) {
                    pb.finish();
                }
            }
            TransferEvent::Log { level, message } => {
                let prefix = match level {
                    Level::Info => "",
                    Level::Warn => "⚠ ",
                    Level::DryRun => "[dry-run] ",
                };
                let _ = mp.println(format!("{prefix}{message}"));
            }
            TransferEvent::Summary(s) => {
                print_summary(&s);
            }
        }
    }
}

pub fn print_summary(s: &TransferSummary) {
    println!("\n━━━ Transfer Summary ━━━\n");
    if s.stats.is_empty() {
        println!("  No data transferred.");
        return;
    }
    let mut table = Table::new();
    table.set_header(vec!["Table", "Rows", "Chunks", "Status"]);
    for st in &s.stats {
        let status = match &st.error {
            None => "✓ OK".to_string(),
            Some(e) => format!("✗ {e}"),
        };
        table.add_row(vec![
            Cell::new(&st.table),
            Cell::new(st.rows_transferred),
            Cell::new(st.chunks),
            Cell::new(status),
        ]);
    }
    println!("{table}");
    println!(
        "\n  Total: {} rows • Time: {:.1}s • Errors: {}",
        s.total_rows, s.elapsed_secs, s.errors
    );
    if s.total_rows > 0 && s.elapsed_secs > 0.0 {
        println!("  Speed: {:.0} rows/sec", s.rows_per_sec);
    }
}

pub fn print_inspection(insp: &Inspection) {
    let mut table = Table::new();
    table.set_header(vec!["Table", "Engine", "Rows", "Size (MB)", "Collation"]);
    let mut total_rows = 0u64;
    let mut total_size = 0.0f64;
    for t in &insp.tables {
        table.add_row(vec![
            Cell::new(&t.name),
            Cell::new(&t.engine),
            Cell::new(t.rows),
            Cell::new(format!("{:.2}", t.size_mb)),
            Cell::new(&t.collation),
        ]);
        total_rows += t.rows;
        total_size += t.size_mb;
    }
    println!("\nSource Database Tables\n{table}");
    println!(
        "\n  Total: {} tables • {} rows • {:.2} MB",
        insp.tables.len(),
        total_rows,
        total_size
    );
    if !insp.views.is_empty() {
        println!("  Views: {}", insp.views.join(", "));
    }
    let procs: Vec<&str> = insp
        .routines
        .iter()
        .filter(|r| r.kind.eq_ignore_ascii_case("PROCEDURE"))
        .map(|r| r.name.as_str())
        .collect();
    let funcs: Vec<&str> = insp
        .routines
        .iter()
        .filter(|r| r.kind.eq_ignore_ascii_case("FUNCTION"))
        .map(|r| r.name.as_str())
        .collect();
    if !procs.is_empty() {
        println!("  Procedures: {}", procs.join(", "));
    }
    if !funcs.is_empty() {
        println!("  Functions: {}", funcs.join(", "));
    }
    if !insp.triggers.is_empty() {
        println!("  Triggers: {}", insp.triggers.join(", "));
    }
}

pub fn print_diff(d: &SchemaDiff) {
    let src: std::collections::BTreeSet<&String> = d.source.iter().collect();
    let dst: std::collections::BTreeSet<&String> = d.dest.iter().collect();
    let mut all: Vec<&String> = src.union(&dst).copied().collect();
    all.sort();

    let mut table = Table::new();
    table.set_header(vec!["Table", "Source", "Dest", "Status"]);
    for name in &all {
        let in_src = src.contains(name);
        let in_dst = dst.contains(name);
        table.add_row(vec![
            Cell::new(name),
            Cell::new(if in_src { "✓" } else { "✗" }),
            Cell::new(if in_dst { "✓" } else { "✗" }),
            Cell::new(diff_status(in_src, in_dst)),
        ]);
    }
    println!("\nSchema Diff: Source vs Destination\n{table}");
    println!(
        "\n  Only in source: {} • Only in dest: {} • In both: {}",
        d.source_only().len(),
        d.dest_only().len(),
        d.in_both().len()
    );
}

#[cfg(test)]
mod tests {
    use super::diff_status;

    #[test]
    fn diff_status_classifies_membership() {
        assert_eq!(diff_status(true, true), "Synced");
        assert_eq!(diff_status(true, false), "Missing at dest");
        assert_eq!(diff_status(false, true), "Extra at dest");
    }
}
