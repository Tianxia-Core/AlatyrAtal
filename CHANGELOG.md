# Changelog — AlatyrAtal

## [v1.1.0] — 2026-12-01
- Hardened JSON-RPC 2.0 MCP stdio server (`alatyratal mcp-stdio`): added full boolean MCP tool `annotations` (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`), strict `additionalProperties: false` schemas, `ping`, `-32700` / `-32601` / `-32602` error resilience, and `isError: true` unknown-tool handling.
- Added end-to-end `mcp-stdio` integration tests achieving 100% (`2/2`) MCP tool coverage (`alatyratal_clear_inference`, `alatyratal_economics`), official `server.json` MCP Registry manifest, tracked `Cargo.lock` for hermetic Nix & CVE audits, and full SPDX `Apache-2.0` `LICENSE`.
- Updated `README.md` with AlatyrAtal's live M8ven badge, full MCP tool documentation parity, and strict `EUR` (`€`) purity.

## [v1.0.0] — 2026-11-19
- Initial open-source (`Apache-2.0`) multi-OS signed release of `AlatyrAtal` (`Alatyr` AK-Zip/EGO spark + 4-Stratum Omni-Lattice Oracle + `Atal` `EFEMERA`->`ETAMANGA` BME + Solidity `AlatyrAtalClearinghouse.sol` + 6-target `.jiva` polyglot contracts + Interactive Web Workbench + MCP server).
