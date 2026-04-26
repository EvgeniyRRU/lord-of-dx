# Lord of DX

`lordofdx` generates CycloneDX SBOM files from existing dependency lockfiles.

The MVP supports:

- Ruby `Gemfile.lock`
- npm `package-lock.json` lockfile versions 2 and 3
- CycloneDX JSON output
- CycloneDX XML output

It does not run package managers, install dependencies, or modify dependency manifests and lockfiles. It reads existing lockfiles and combines all supported lockfiles found in a project into one BOM. If `--output` is omitted, the BOM file is written into the project directory.

## Usage

```shell
cargo run -p lord-of-dx-cli -- --path /path/to/project --format json
cargo run -p lord-of-dx-cli -- --path /path/to/project --output /tmp/bom.xml --format xml
```

The executable name is `lordofdx`.
