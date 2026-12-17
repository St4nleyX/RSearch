// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::Duration;

use rustxng::aggregator::Searcher;
use rustxng::probe::{self, ProbeOptions};
use rustxng::settings::Profile;
use rustxng::web::engine_views;
use serde::Serialize;

use crate::{AppError, EnginesCmd, OutputFormat, ProbeCmd};

#[derive(Debug, Serialize)]
struct EngineInfo {
    name: String,
    shortcut: String,
    categories: Vec<String>,
    paging: bool,
    time_range_support: bool,
    language_support: bool,
    safesearch: bool,
}

pub fn run_engines(
    searcher: &Searcher,
    cmd: EnginesCmd,
    format: OutputFormat,
) -> Result<(), AppError> {
    let filter = cmd
        .category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);

    let mut views: Vec<EngineInfo> = engine_views(searcher)
        .into_iter()
        .filter(|v| {
            let Some(ref needle) = filter else {
                return true;
            };
            v.categories
                .iter()
                .any(|cat| cat.to_lowercase().contains(needle))
        })
        .map(|v| EngineInfo {
            name: v.name,
            shortcut: v.shortcut,
            categories: v.categories,
            paging: v.paging,
            time_range_support: v.time_range_support,
            language_support: v.language_support,
            safesearch: v.safesearch,
        })
        .collect();

    views.sort_by_key(|a| a.name.to_lowercase());

    match format {
        OutputFormat::Md => {
            println!("| Name | Shortcut | Categories | Paging | Time Range | Lang |");
            println!("| --- | --- | --- | --- | --- | --- |");
            for item in &views {
                println!(
                    "| {} | {} | {} | {} | {} | {} |",
                    item.name,
                    item.shortcut,
                    item.categories.join(", "),
                    item.paging,
                    item.time_range_support,
                    item.language_support
                );
            }
            println!("\nTotal: {} engines", views.len());
        }
        OutputFormat::Json => {
            let out = serde_json::to_string_pretty(&views)
                .map_err(|err| AppError::runtime(err.to_string()))?;
            println!("{out}");
        }
        OutputFormat::Jsonl => {
            for item in &views {
                let line = serde_json::to_string(item)
                    .map_err(|err| AppError::runtime(err.to_string()))?;
                println!("{line}");
            }
        }
    }

    Ok(())
}

pub async fn run_probe(
    searcher: &Searcher,
    profile: Profile,
    cmd: ProbeCmd,
    format: OutputFormat,
) -> Result<(), AppError> {
    if !cmd.timeout.is_finite() || cmd.timeout <= 0.0 {
        return Err(AppError::validation(
            "timeout must be a finite positive number of seconds",
        ));
    }

    let options = ProbeOptions {
        query: cmd.query,
        timeout: Duration::from_secs_f64(cmd.timeout),
        concurrency: cmd.concurrency.max(1),
    };

    let summary = probe::run(searcher, &options).await;

    match format {
        OutputFormat::Md => {
            for report in &summary.engines {
                println!("{}", report.line());
            }
            let totals = summary.totals();
            let counts: Vec<String> = totals
                .iter()
                .map(|(status, count)| format!("{status}={count}"))
                .collect();
            println!(
                "\nSummary (profile={}, total={}): {}",
                profile.name(),
                summary.engines.len(),
                counts.join(", ")
            );
        }
        OutputFormat::Json => {
            let json = serde_json::to_string_pretty(&summary.to_json(profile.name()))
                .map_err(|err| AppError::runtime(err.to_string()))?;
            println!("{json}");
        }
        OutputFormat::Jsonl => {
            for report in &summary.engines {
                let line = serde_json::to_string(report)
                    .map_err(|err| AppError::runtime(err.to_string()))?;
                println!("{line}");
            }
        }
    }

    Ok(())
}
