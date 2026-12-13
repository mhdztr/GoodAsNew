//! Offline report exporters (Markdown, self-contained HTML, and RFC-4180 inventory CSV).

pub mod csv;
pub mod html;
pub mod markdown;

pub use csv::{export_comparison_html, export_comparison_markdown, export_inventory_csv};
pub use html::export_html;
pub use markdown::export_markdown;

use crate::schema::SystemReport;

pub(crate) const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

pub(crate) fn format_gb(bytes: u64) -> String {
    format!("{:.0} GB", bytes as f64 / GIB)
}

pub(crate) fn format_identity_title(report: &SystemReport) -> String {
    match (&report.identity.manufacturer, &report.identity.model) {
        (Some(mfr), Some(model)) => {
            if model
                .to_ascii_lowercase()
                .starts_with(&mfr.to_ascii_lowercase())
            {
                model.clone()
            } else {
                format!("{mfr} {model}")
            }
        }
        (None, Some(model)) => model.clone(),
        (Some(mfr), None) => mfr.clone(),
        (None, None) => "Unknown System".to_string(),
    }
}
