use std::{fs, path::PathBuf};

use anyhow::{Context, Result, bail};
use clap::{Parser, ValueEnum};
use lord_of_dx_ring_of_power::{Component, OutputFormat, build_bom_content};

const DISABLE_REGISTRY_ENRICHMENT_ENV: &str = "LORD_OF_DX_DISABLE_REGISTRY_ENRICHMENT";

#[derive(Debug, Parser)]
#[command(name = "lordofdx")]
pub struct Args {
    #[arg(short, long, default_value = ".")]
    pub path: PathBuf,
    #[arg(short, long)]
    pub output: Option<PathBuf>,
    #[arg(short, long, value_enum, default_value_t = CliFormat::Json)]
    pub format: CliFormat,
    #[arg(short, long)]
    pub verbose: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliFormat {
    Json,
    Xml,
}

pub fn run_blocking() -> Result<()> {
    tokio::runtime::Runtime::new()?.block_on(run(Args::parse()))
}

pub async fn run(args: Args) -> Result<()> {
    let Args {
        path,
        output,
        format,
        verbose,
    } = args;
    let mut components: Vec<Component> = Vec::new();
    let gemfile = path.join("Gemfile.lock");
    let package_lock = path.join("package-lock.json");
    let mut found_supported_lockfile = false;
    let disable_registry_enrichment = std::env::var_os(DISABLE_REGISTRY_ENRICHMENT_ENV).is_some();

    if gemfile.exists() {
        found_supported_lockfile = true;
        if disable_registry_enrichment {
            components.extend(
                lord_of_dx_ring_of_rubygem::components_from_gemfile_lock_without_enrichment(
                    &gemfile,
                )?,
            );
        } else {
            components
                .extend(lord_of_dx_ring_of_rubygem::components_from_gemfile_lock(&gemfile).await?);
        }
    }

    if package_lock.exists() {
        found_supported_lockfile = true;
        if disable_registry_enrichment {
            components.extend(
                lord_of_dx_ring_of_npm::components_from_package_lock_without_enrichment(
                    &package_lock,
                )?,
            );
        } else {
            components
                .extend(lord_of_dx_ring_of_npm::components_from_package_lock(&package_lock).await?);
        }
    }

    if !found_supported_lockfile {
        bail!("no supported lockfiles found in {}", path.display());
    }

    let output_format = match format {
        CliFormat::Json => OutputFormat::Json,
        CliFormat::Xml => OutputFormat::Xml,
    };
    let content = build_bom_content(components, output_format)?;
    let output = output.unwrap_or_else(|| match format {
        CliFormat::Json => path.join("bom.json"),
        CliFormat::Xml => path.join("bom.xml"),
    });

    fs::write(&output, content)
        .with_context(|| format!("failed to write BOM file {}", output.display()))?;

    if verbose {
        eprintln!("wrote {}", output.display());
    }

    Ok(())
}
