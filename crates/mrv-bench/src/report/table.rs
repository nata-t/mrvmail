use std::fmt::Write as _;

use super::Row;
use crate::machine::Machine;

/// The table the learning site and the terminal show. `corpus` is how many
/// messages the prepared corpus holds, since B3 and B5 depend on it.
#[must_use]
pub fn markdown(rows: &[Row], machine: &Machine, corpus: Option<u32>) -> String {
    let mut out =
        String::from("| Budget | Measure | Value | Limit | Met |\n|---|---|---|---|---|\n");
    for r in rows {
        let met = if r.met { "yes" } else { "no" };
        let (value, limit, unit) = (r.value, r.limit, r.unit);
        let _ = writeln!(
            out,
            "| {} | {} | {value:.1} {unit} | {limit} {unit} | {met} |",
            r.budget, r.measure
        );
    }
    if let Some(messages) = corpus {
        let _ = writeln!(out, "\nCorpus: {messages} messages in the timed import.");
    }
    let power = match machine.on_ac {
        Some(true) => "on mains power",
        Some(false) => "on battery",
        None => "power unknown",
    };
    let (cpu, cores, memory, os) = (&machine.cpu, machine.cores, machine.memory_gib, &machine.os);
    let _ = writeln!(out, "\n{cpu}, {cores} cores, {memory} GiB, {os}, {power}.");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ImportRun;

    #[test]
    fn the_table_marks_each_budget_met_or_not() {
        let machine = Machine {
            cpu: "Test CPU".into(),
            cores: 4,
            memory_gib: 8,
            os: "Linux".into(),
            on_ac: Some(false),
        };
        let rows = [
            Row::new("B3", "Open", 42.0, 100.0),
            Row::new("B7", "Import", 600.0, 300.0),
        ];
        let table = markdown(&rows, &machine, Some(100_000));
        assert!(
            table.contains("| B3 | Open | 42.0 ms | 100 ms | yes |"),
            "{table}"
        );
        assert!(
            table.contains("| B7 | Import | 600.0 s | 300 s | no |"),
            "{table}"
        );
        assert!(table.contains("Corpus: 100000 messages"), "{table}");
        assert!(
            table.contains("Test CPU, 4 cores, 8 GiB, Linux, on battery."),
            "{table}"
        );
    }

    #[test]
    fn an_import_run_projects_to_500k() {
        let run = ImportRun {
            messages: 100_000,
            seconds: 50.0,
        };
        assert!((run.per_second() - 2_000.0).abs() < f64::EPSILON);
        assert!((run.projected_500k() - 250.0).abs() < 1e-9);
    }
}
