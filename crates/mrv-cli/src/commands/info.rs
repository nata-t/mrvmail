use std::fmt::Write;

use mrv_core::{Core, CoreConfig, CoreInfo};

/// `mrv info`: opens the core, prints what the Core status card shows.
pub async fn run(config: CoreConfig, json: bool) -> anyhow::Result<()> {
    let core = Core::open(config)?;
    let info = core.info().await?;
    core.shutdown()?;
    if json {
        println!("{}", serde_json::to_string_pretty(&info)?);
    } else {
        print!("{}", as_text(&info));
    }
    Ok(())
}

fn as_text(info: &CoreInfo) -> String {
    let rows = [
        ("version", info.version.clone()),
        ("data folder", info.data_dir.clone()),
        ("schema version", info.schema_version.to_string()),
        ("database size", human_size(info.db_size_bytes)),
    ];
    let mut text = String::new();
    for (label, value) in rows {
        // Writing to a String can't fail.
        let _ = writeln!(text, "{label:<16}{value}");
    }
    text
}

/// Sizes the way people read them: `4.0 KiB (4096 bytes)`.
fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KiB", "MiB", "GiB", "TiB"];
    if bytes < 1024 {
        return format!("{bytes} bytes");
    }
    #[allow(clippy::cast_precision_loss)] // one decimal place is all we show
    let mut size = bytes as f64 / 1024.0;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    format!("{size:.1} {} ({bytes} bytes)", UNITS[unit])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_human_readable() {
        assert_eq!(human_size(512), "512 bytes");
        assert_eq!(human_size(4096), "4.0 KiB (4096 bytes)");
        assert_eq!(human_size(3 * 1024 * 1024), "3.0 MiB (3145728 bytes)");
    }

    #[test]
    fn text_output_aligns_labels() {
        let info = CoreInfo {
            version: "0.1.0".into(),
            data_dir: "/tmp/x".into(),
            schema_version: 1,
            db_size_bytes: 4096,
        };
        let text = as_text(&info);
        assert!(text.starts_with("version         0.1.0\n"));
        assert!(text.contains("schema version  1\n"));
        assert!(text.contains("database size   4.0 KiB (4096 bytes)\n"));
    }
}
