# Multi-Ecosystem SBOM Generator Design

## Purpose

`lord-of-dx` will become a generic lockfile-based CycloneDX SBOM generator. It will read existing dependency lockfiles, enrich package metadata through ecosystem registries when useful, and emit one combined CycloneDX BOM.

The project starts with Ruby and npm support, but the architecture must be ready for more ecosystems without redesigning the core.

## MVP Scope

Supported inputs:

- Ruby `Gemfile.lock`
- npm `package-lock.json`

Supported outputs:

- CycloneDX `bom.json`
- CycloneDX `bom.xml`

The tool must only work from existing lockfiles. It must not run package managers, install dependencies, update lockfiles, or resolve dependencies that are not already represented in lockfiles.

Network access is allowed for registry metadata enrichment, following the current `cyclonedx-rs-gem` model. Network enrichment must not be treated as dependency resolution.

## Product Behavior

The `lordofdx` executable receives a project path and output options, scans the path for supported lockfiles, and generates one combined BOM.

Behavior rules:

- If no supported lockfiles are found, the command fails with a clear error.
- If one supported lockfile is found, that lockfile is processed by its ecosystem crate.
- If multiple supported lockfiles are found, all are processed and merged into one BOM.
- Components are deduplicated only by canonical package URL.
- Components from different ecosystems remain distinct even when their names and versions match.
- Registry metadata failures should not prevent BOM generation when enough lockfile data exists to emit a component.

## Workspace Architecture

Use a Cargo workspace with separate crates from the start.

### `lord-of-dx-cli`

Binary crate. The executable name is `lordofdx`.

Responsibilities:

- Parse CLI arguments.
- Scan project paths for supported lockfiles.
- Dispatch discovered lockfiles to ecosystem crates.
- Select output file path and format.
- Call `lord-of-dx-ring-of-power` to build the final BOM file content.
- Write the final BOM file.
- Present user-facing errors, warnings, and verbose output.

The CLI must not parse ecosystem lockfile internals directly, build CycloneDX structures, deduplicate components, or serialize BOM content. Its final responsibility is file I/O: write the string returned by `lord-of-dx-ring-of-power` to disk.

### `lord-of-dx-ring-of-power`

Core library crate.

Responsibilities:

- Define common component types used by ecosystem crates.
- Define the CycloneDX BOM model.
- Serialize BOMs to JSON and XML.
- Expose the high-level BOM creation API used by the CLI.
- Deduplicate components by canonical purl.
- Define shared error and warning types.
- Define adapter traits for ecosystem crates.
- Define registry-client abstractions for metadata enrichment.

This crate owns the stable contracts that future ecosystem crates implement.

### BOM Creation Contract

`lord-of-dx-cli` dispatches discovered lockfiles to ecosystem crates and receives component collections plus warnings. It then passes those results and the requested output format to `lord-of-dx-ring-of-power`.

`lord-of-dx-ring-of-power` owns the complete BOM creation pipeline:

- Normalize component data returned by ecosystem crates.
- Deduplicate components by canonical purl.
- Build the CycloneDX BOM structure.
- Serialize the BOM as JSON or XML.
- Return the serialized BOM content to the CLI.

The core API should return an owned `String` for serialized BOM content. A borrowed `&str`/string slice is not appropriate for this boundary because serialization creates new content owned by the core function, and the CLI needs an owned value it can write after the function returns.

### `lord-of-dx-ring-of-rubygem`

Ruby ecosystem crate.

Responsibilities:

- Detect and parse `Gemfile.lock`.
- Extract Ruby gem package identities, including platform-specific gems.
- Build canonical RubyGems purls.
- Enrich components from RubyGems metadata where useful.
- Return components and warnings through core interfaces.

### `lord-of-dx-ring-of-npm`

npm ecosystem crate.

Responsibilities:

- Detect and parse `package-lock.json`.
- Support npm lockfile versions 2 and 3 for the MVP.
- Extract npm package identities, including scoped packages.
- Build canonical npm purls.
- Enrich components from npm registry metadata where useful.
- Return components and warnings through core interfaces.

## Data Flow

1. `lordofdx` receives options such as project path, output path, format, verbosity, and network-related settings.
2. The CLI scans the project path for supported lockfiles.
3. The CLI dispatches each detected lockfile to the matching ecosystem crate.
4. Each ecosystem crate parses its lockfile into package identities.
5. Each ecosystem crate enriches package identities through registry calls when metadata is needed.
6. Ecosystem crates return components and warnings to the CLI.
7. The CLI passes all component collections and the requested format to `lord-of-dx-ring-of-power`.
8. `lord-of-dx-ring-of-power` merges, deduplicates, builds, and serializes one CycloneDX BOM.
9. `lord-of-dx-ring-of-power` returns serialized BOM content as an owned `String`.
10. The CLI writes that string to `bom.json` or `bom.xml`.

## Error Handling

Fatal errors:

- Project path cannot be read.
- No supported lockfiles are found.
- Output path cannot be written.
- A lockfile is structurally invalid enough that its ecosystem crate cannot safely parse it.
- BOM serialization fails.

Warnings:

- Registry metadata is unavailable for a package.
- Optional fields such as license, hash, author, or description are unavailable.
- One package cannot be enriched but can still be represented from lockfile data.

Warnings should be visible in verbose mode and summarized at the end of execution.

## Testing Strategy

Each crate should be tested at its boundary.

`lord-of-dx-ring-of-rubygem` tests:

- Realistic `Gemfile.lock` fixtures.
- Empty and invalid lockfiles.
- Platform-specific gems.
- RubyGems response mapping.

`lord-of-dx-ring-of-npm` tests:

- `package-lock.json` fixtures.
- Scoped packages.
- Transitive dependencies.
- Empty and invalid lockfiles.
- npm registry response mapping.

`lord-of-dx-ring-of-power` tests:

- CycloneDX JSON serialization.
- CycloneDX XML serialization.
- Canonical purl deduplication.
- Warning aggregation.

`lord-of-dx-cli` tests:

- Lockfile discovery.
- No-lockfile failure.
- Multiple lockfiles producing one BOM.
- Output format selection.

## Explicit Non-Goals For MVP

- Running package managers.
- Resolving dependencies not already present in lockfiles.
- SPDX output.
- pnpm, Yarn, Bun, Go, Python, or other ecosystem support.
- npm lockfile version 1 compatibility.
- Vulnerability scanning.
- License policy enforcement.
- Deep monorepo graph semantics beyond scanning supported lockfiles and merging components.

## Future Extension Path

New ecosystem support should be added as new crates implementing the core adapter traits. Examples:

- `lord-of-dx-ring-of-pnpm`
- `lord-of-dx-ring-of-yarn`
- `lord-of-dx-ring-of-bun`
- `lord-of-dx-ring-of-go`
- `lord-of-dx-ring-of-python`

The CLI should only need registry updates for new adapters; core BOM construction and serialization should remain unchanged.
