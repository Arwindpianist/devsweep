//! Human and machine-readable reporting for scan results.

use serde::Serialize;

use crate::scanner::ArtifactMatch;

/// Pretty-print a sorted table of matches plus a reclaimable total.
pub fn print_table(matches: &[ArtifactMatch]) {
    if matches.is_empty() {
        println!("No reclaimable artifacts found.");
        return;
    }

    println!("{:<12} {:>10} {:>8}  PATH", "KIND", "SIZE", "AGE");
    println!("{}", "-".repeat(72));

    for m in matches {
        println!(
            "{:<12} {:>10} {:>7}d  {}",
            m.kind.as_str(),
            format_bytes(m.size_bytes),
            m.age_days,
            m.path.display()
        );
    }

    println!("{}", "-".repeat(72));
    println!(
        "Total reclaimable: {} across {} path(s)",
        format_bytes(total_bytes(matches)),
        matches.len()
    );
}

/// Emit a JSON summary suitable for scripts (`--json`).
pub fn print_json(matches: &[ArtifactMatch]) -> anyhow::Result<()> {
    #[derive(Serialize)]
    struct Summary<'a> {
        count: usize,
        total_bytes: u64,
        total_human: String,
        artifacts: &'a [ArtifactMatch],
    }

    let summary = Summary {
        count: matches.len(),
        total_bytes: total_bytes(matches),
        total_human: format_bytes(total_bytes(matches)),
        artifacts: matches,
    };

    println!("{}", serde_json::to_string_pretty(&summary)?);
    Ok(())
}

pub fn total_bytes(matches: &[ArtifactMatch]) -> u64 {
    matches.iter().map(|m| m.size_bytes).sum()
}

/// Format byte counts with binary units (KiB/MiB/GiB).
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} {}", UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}
