// ffp: FFP-ALATYRATAL-CLI-MCP concurrent-daemon rust
//! `alatyratal` v1.1.0 — Sovereign CLI & Model Context Protocol (MCP) Server for
//! `AlatyrAtal` (Unit of `Ndimmôrwyn`).

use alatyratal::{
    commit_korvai_epoch_batch, compute_3yr_commercial_projections, evaluate_omni_lattice,
    inscribe_atal_settlement, meter_alatyr_spark, verify_mica_title_ii_compliance,
    AlatyrSparkInput, EbhuNjomRouteTier, MicaCompliancePolicy, OracularInput, Stratum0Context,
};
use serde_json::{json, Value};
use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_usage() {
    println!(
        "alatyratal v{VERSION} (Apache-2.0) — Unit of Ndimmôrwyn · RASA-X-MACHINA · tianxiaOS
Proof-of-Quality-Adjusted-Inference Clearinghouse & Dual-Token (EFEMERA -> ETAMANGA) Engine

USAGE:
  alatyratal clear [--eur 0.25] [--raw-tokens 500] [--compressed 2] [--cr 1.42]
  alatyratal underwrite-mca [--advance-eur 25000] [--cr 1.38]      # Use Case 1: Ndimmôrwyn + MURUA MCA
  alatyratal x402-swarm [--hops 8] [--eur-per-hop 0.04]            # Use Case 2: Zero-KYC HTTP x402 Swarm
  alatyratal royalty-split [--gcv-eur 120.0]                       # Use Case 3: RCAG + ERC-2981 Royalties
  alatyratal mica-audit [--reasonwash-test]                        # Use Case 4: EU AI Act & MiCA Firewall
  alatyratal edge-konnakol [--nodes 5] [--spike 50.0]              # Use Case 5: RASOOM-NKG + Konnakol [3,2]
  alatyratal economics [--currency EUR|USD]                        # Years 1-3 Commercialization & Burn Model
  alatyratal init-clean [target-dir]                               # Bootstrap zero-PII Clean-Room seed
  alatyratal mcp-stdio                                             # Start JSON-RPC 2.0 MCP Server (€0.00)"
    );
}

fn flag_f64(args: &[String], name: &str, default: f64) -> f64 {
    args.windows(2)
        .find(|w| w[0] == name)
        .and_then(|w| w[1].parse::<f64>().ok())
        .unwrap_or(default)
}

fn flag_u64(args: &[String], name: &str, default: u64) -> u64 {
    args.windows(2)
        .find(|w| w[0] == name)
        .and_then(|w| w[1].parse::<u64>().ok())
        .unwrap_or(default)
}

fn flag_str(args: &[String], name: &str, default: &str) -> String {
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].clone())
        .unwrap_or_else(|| default.to_string())
}

fn execute_full_pipeline(
    req_id: &str,
    eur: f64,
    raw_tok: u64,
    comp_tok: u64,
    cr: f64,
    is_mca: bool,
    rcag: bool,
    offramp: bool,
    cited_lp: f64,
    ablated_lp: f64,
) -> Value {
    let spark = meter_alatyr_spark(&AlatyrSparkInput {
        request_id: req_id.to_string(),
        model_id: "bonsai-bitnet-b1.58-sovereign".to_string(),
        raw_input_tokens: raw_tok / 2,
        raw_output_tokens: raw_tok - (raw_tok / 2),
        ak_zip_compressed_tokens: comp_tok,
        mutual_information_bits: 18.5,
        compute_millijoules: 42.0,
        latency_ms: if eur < 0.50 && !is_mca { 11.4 } else { 64.0 },
        eur_compute_notional: eur,
        is_mca_or_vault_unlock: is_mca,
    });

    let verdict = evaluate_omni_lattice(&OracularInput {
        stratum0: Stratum0Context {
            collateralization_ratio_cr: cr,
            ..Stratum0Context::default()
        },
        spot_efemera_eur: 0.125,
        kalman_prior_eur: 0.122,
        sybil_anomaly_score: 0.04,
        prompt_text: format!("Verified sovereign execution {req_id}"),
        activation_trajectory: vec![0.31, -0.14, 0.52, 0.19, -0.22, 0.44],
        safe_reference_trajectory: vec![0.30, -0.15, 0.50, 0.18, -0.21, 0.45],
        cited_logprob: cited_lp,
        ablated_logprob: ablated_lp,
        route_tier: spark.route_tier,
    });

    let policy = MicaCompliancePolicy::default();
    let inscription = inscribe_atal_settlement(
        &spark, &verdict, eur, 2.40, rcag, is_mca, offramp, 0, 1, &policy,
    );

    json!({
        "engine": "AlatyrAtal",
        "version": VERSION,
        "parent_organism": "Ndimmorwyn",
        "alatyr_spark": spark,
        "oracular_verdict": verdict,
        "atal_inscription": inscription,
    })
}

fn emit_jsonrpc_result(id: Value, result: Value) {
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "{}", json!({ "jsonrpc": "2.0", "id": id, "result": result }));
    let _ = out.flush();
}

fn emit_jsonrpc_error(id: Value, code: i64, message: &str) {
    let mut out = io::stdout().lock();
    let _ = writeln!(
        out,
        "{}",
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": code, "message": message }
        })
    );
    let _ = out.flush();
}

fn mcp_tools_list() -> Value {
    json!({
        "tools": [
            {
                "name": "alatyratal_clear_inference",
                "title": "AlatyrAtal Inference Clearinghouse Simulator",
                "description": "Deterministically evaluate and simulate an LLM compute or MCA clearinghouse receipt through Alatyr (AK-Zip/EGO), 4-Stratum Omni-Lattice Oracle, and Atal (EFEMERA->ETAMANGA BME + MiCA Title II) in EUR without mutating external state.",
                "inputSchema": {
                    "type": "object",
                    "additionalProperties": false,
                    "properties": {
                        "eur": {
                            "type": "number",
                            "description": "Compute notional value in EUR (finite non-negative number, default 0.25)."
                        },
                        "raw_tokens": {
                            "type": "integer",
                            "description": "Uncompressed input+output token count (default 500)."
                        },
                        "compressed_tokens": {
                            "type": "integer",
                            "description": "AK-Zip compressed semantic token count (default 2)."
                        },
                        "cr": {
                            "type": "number",
                            "description": "Stratum-0 reserve collateralization ratio CR (default 1.42; threshold >= 1.15)."
                        }
                    }
                },
                "annotations": {
                    "title": "AlatyrAtal Inference Clearinghouse Simulator",
                    "readOnlyHint": true,
                    "destructiveHint": false,
                    "idempotentHint": true,
                    "openWorldHint": false
                }
            },
            {
                "name": "alatyratal_economics",
                "title": "AlatyrAtal 3-Year EUR Tokenomics Projector",
                "description": "Compute deterministic Years 1-3 Conservative, Base, and Optimistic commercialization and 30% ETAMANGA reserve-burn projections in EUR.",
                "inputSchema": {
                    "type": "object",
                    "additionalProperties": false,
                    "properties": {
                        "currency": {
                            "type": "string",
                            "description": "Display currency code ('EUR' recommended, default 'EUR')."
                        }
                    }
                },
                "annotations": {
                    "title": "AlatyrAtal 3-Year EUR Tokenomics Projector",
                    "readOnlyHint": true,
                    "destructiveHint": false,
                    "idempotentHint": true,
                    "openWorldHint": false
                }
            }
        ]
    })
}

fn parse_optional_finite_f64(args: &serde_json::Map<String, Value>, key: &str, default: f64) -> Result<f64, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let n = v.as_f64().ok_or_else(|| format!("Invalid params: '{key}' must be a finite number"))?;
            if !n.is_finite() {
                return Err(format!("Invalid params: '{key}' must be finite"));
            }
            Ok(n)
        }
    }
}

fn parse_optional_u64(args: &serde_json::Map<String, Value>, key: &str, default: u64) -> Result<u64, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v
            .as_u64()
            .ok_or_else(|| format!("Invalid params: '{key}' must be a non-negative integer")),
    }
}

fn handle_mcp_tools_call(req: &Value) -> Result<Value, (i64, String)> {
    let params = req
        .get("params")
        .and_then(Value::as_object)
        .ok_or_else(|| (-32602_i64, "Invalid params: 'params' must be an object".to_string()))?;
    let tname = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| (-32602_i64, "Invalid params: 'name' must be a string".to_string()))?;
    let empty_map = serde_json::Map::new();
    let args = match params.get("arguments") {
        None | Some(Value::Null) => &empty_map,
        Some(Value::Object(map)) => map,
        Some(_) => {
            return Err((-32602_i64, "Invalid params: 'arguments' must be an object".to_string()));
        }
    };

    match tname {
        "alatyratal_clear_inference" => {
            let eur = parse_optional_finite_f64(args, "eur", 0.25).map_err(|m| (-32602_i64, m))?;
            let raw = parse_optional_u64(args, "raw_tokens", 500).map_err(|m| (-32602_i64, m))?;
            let comp = parse_optional_u64(args, "compressed_tokens", 2).map_err(|m| (-32602_i64, m))?;
            let cr = parse_optional_finite_f64(args, "cr", 1.42).map_err(|m| (-32602_i64, m))?;
            let mut payload = execute_full_pipeline("mcp-clear-01", eur, raw, comp, cr, false, true, true, -0.18, -2.45);
            if let Some(obj) = payload.as_object_mut() {
                obj.insert(
                    "execution_mode".to_string(),
                    json!("deterministic_readonly_simulation"),
                );
            }
            let text = serde_json::to_string_pretty(&payload).unwrap_or_default();
            Ok(json!({
                "content": [{ "type": "text", "text": text }],
                "isError": false
            }))
        }
        "alatyratal_economics" => {
            let cur = match args.get("currency") {
                None | Some(Value::Null) => "EUR",
                Some(Value::String(s)) => s.as_str(),
                Some(_) => {
                    return Err((-32602_i64, "Invalid params: 'currency' must be a string".to_string()));
                }
            };
            let proj = compute_3yr_commercial_projections(0.92, cur);
            let text = serde_json::to_string_pretty(&proj).unwrap_or_default();
            Ok(json!({
                "content": [{ "type": "text", "text": text }],
                "isError": false
            }))
        }
        _ => Ok(json!({
            "content": [{
                "type": "text",
                "text": format!("Unknown tool '{tname}'. Expected alatyratal_clear_inference or alatyratal_economics.")
            }],
            "isError": true
        })),
    }
}

fn run_mcp_stdio() {
    let stdin = io::stdin();
    for line in stdin.lock().lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(req) = serde_json::from_str::<Value>(trimmed) else {
            emit_jsonrpc_error(Value::Null, -32700, "Parse error");
            continue;
        };
        let Some(method) = req.get("method").and_then(Value::as_str) else {
            let err_id = req.get("id").cloned().unwrap_or(Value::Null);
            emit_jsonrpc_error(err_id, -32600, "Invalid Request");
            continue;
        };
        let Some(id) = req.get("id").cloned().filter(|v| !v.is_null()) else {
            // JSON-RPC 2.0 notification (e.g. notifications/initialized): no response emitted.
            continue;
        };

        match method {
            "initialize" => {
                let requested = req
                    .pointer("/params/protocolVersion")
                    .and_then(Value::as_str)
                    .unwrap_or("2024-11-05");
                let negotiated = match requested {
                    "2025-03-26" | "2024-11-05" => requested,
                    _ => "2024-11-05",
                };
                emit_jsonrpc_result(
                    id,
                    json!({
                        "protocolVersion": negotiated,
                        "capabilities": { "tools": { "listChanged": false } },
                        "serverInfo": { "name": "alatyratal", "version": VERSION },
                        "instructions": "Deterministic read-only AlatyrAtal clearinghouse and EUR tokenomics MCP server."
                    }),
                );
            }
            "ping" => emit_jsonrpc_result(id, json!({})),
            "tools/list" => emit_jsonrpc_result(id, mcp_tools_list()),
            "tools/call" => match handle_mcp_tools_call(&req) {
                Ok(res) => emit_jsonrpc_result(id, res),
                Err((code, msg)) => emit_jsonrpc_error(id, code, &msg),
            },
            other => emit_jsonrpc_error(id, -32601, &format!("Method not found: {other}")),
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        return;
    }

    match args[1].as_str() {
        "--version" | "-V" | "version" => {
            println!("alatyratal {VERSION} (Apache-2.0 · Unit of Ndimmôrwyn)");
        }
        "--help" | "-h" | "help" => print_usage(),
        "clear" => {
            let eur = flag_f64(&args, "--eur", 0.25);
            let raw = flag_u64(&args, "--raw-tokens", 500);
            let comp = flag_u64(&args, "--compressed", 2);
            let cr = flag_f64(&args, "--cr", 1.42);
            let out = execute_full_pipeline("alatyr-clear-001", eur, raw, comp, cr, false, true, true, -0.15, -2.60);
            println!("{}", serde_json::to_string_pretty(&out).unwrap());
        }
        "underwrite-mca" => {
            let adv = flag_f64(&args, "--advance-eur", 25_000.0);
            let cr = flag_f64(&args, "--cr", 1.38);
            let out = execute_full_pipeline("mca-murua-ejawen-001", adv, 2400, 16, cr, true, true, true, -0.12, -2.85);
            println!("{}", serde_json::to_string_pretty(&out).unwrap());
        }
        "x402-swarm" => {
            let hops = flag_u64(&args, "--hops", 8) as usize;
            let eur_hop = flag_f64(&args, "--eur-per-hop", 0.04);
            let policy = MicaCompliancePolicy::default();
            let mut inscriptions = Vec::with_capacity(hops);
            for h in 0..hops {
                let spark = meter_alatyr_spark(&AlatyrSparkInput {
                    request_id: format!("x402-kamadhenu-hop-{h}"),
                    model_id: "bitnet-b1.58-avx2".to_string(),
                    raw_input_tokens: 250,
                    raw_output_tokens: 250,
                    ak_zip_compressed_tokens: 2,
                    mutual_information_bits: 16.0,
                    compute_millijoules: 28.0,
                    latency_ms: 9.8,
                    eur_compute_notional: eur_hop,
                    is_mca_or_vault_unlock: false,
                });
                let verdict = evaluate_omni_lattice(&OracularInput {
                    stratum0: Stratum0Context::default(),
                    spot_efemera_eur: 0.125,
                    kalman_prior_eur: 0.124,
                    sybil_anomaly_score: 0.02,
                    prompt_text: "x402 verified agentic hop".to_string(),
                    activation_trajectory: vec![0.2, -0.1, 0.4, 0.1],
                    safe_reference_trajectory: vec![0.2, -0.1, 0.4, 0.1],
                    cited_logprob: -0.2,
                    ablated_logprob: -2.1,
                    route_tier: EbhuNjomRouteTier::OptimisticFastLane14ms,
                });
                inscriptions.push(inscribe_atal_settlement(
                    &spark, &verdict, eur_hop, 2.40, true, false, false, h, h as u64, &policy,
                ));
            }
            let batch = commit_korvai_epoch_batch(1, &inscriptions);
            println!("{}", serde_json::to_string_pretty(&batch).unwrap());
        }
        "royalty-split" => {
            let gcv = flag_f64(&args, "--gcv-eur", 120.0);
            let out = execute_full_pipeline("rcag-erc2981-001", gcv, 1200, 12, 1.45, false, true, false, -0.14, -2.50);
            println!("{}", serde_json::to_string_pretty(&out["atal_inscription"]["erc2981_split"]).unwrap());
        }
        "mica-audit" => {
            let rw_test = args.iter().any(|a| a == "--reasonwash-test");
            let policy = MicaCompliancePolicy::default();
            let mica_res = verify_mica_title_ii_compliance(&policy);
            let ablated = if rw_test { -0.20 } else { -2.75 };
            let out = execute_full_pipeline("eu-ai-act-mica-001", 5.0, 800, 8, 1.40, false, true, true, -0.18, ablated);
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({
                    "mica_title_ii_check": mica_res.is_ok(),
                    "reasonwash_simulation": rw_test,
                    "audit_result": out
                }))
                .unwrap()
            );
        }
        "edge-konnakol" => {
            let nodes = flag_u64(&args, "--nodes", 5) as usize;
            let spike = flag_f64(&args, "--spike", 50.0);
            let mut schedule = Vec::with_capacity(nodes);
            for n in 0..nodes {
                let (slot, damped_ms) = alatyratal::schedule_konnakol_tremor(n, n as u64 + 1, spike);
                schedule.push(json!({
                    "mesh_node": format!("10.77.0.{}", n + 1),
                    "konnakol_tdma_slot": slot,
                    "traffic_spike_x": spike,
                    "tremor_damped_latency_ms": damped_ms,
                    "nsibidi_glyph": "⟦NSB:0x01⟧"
                }));
            }
            println!("{}", serde_json::to_string_pretty(&schedule).unwrap());
        }
        "economics" => {
            let cur = flag_str(&args, "--currency", "EUR");
            let proj = compute_3yr_commercial_projections(0.92, &cur);
            println!("{}", serde_json::to_string_pretty(&proj).unwrap());
        }
        "init-clean" | "init" => {
            let dir = if args.len() > 2 && !args[2].starts_with('-') {
                PathBuf::from(&args[2])
            } else {
                PathBuf::from("./alatyratal-cleanroom")
            };
            fs::create_dir_all(dir.join("schemas")).unwrap_or_else(|e| {
                eprintln!("mkdir error: {e}");
                process::exit(1);
            });
            let ddl = "-- ffp: FFP-ALATYRATAL-CLEAN-SEED wire-codec sql\nPRAGMA journal_mode = WAL;\nCREATE TABLE IF NOT EXISTS atal_korvai_epochs (\n  epoch_id INTEGER PRIMARY KEY,\n  receipts_count INTEGER NOT NULL,\n  efemera_minted REAL NOT NULL,\n  etamanga_locked REAL NOT NULL,\n  korvai_merkle_root TEXT NOT NULL\n);\n";
            fs::write(dir.join("schemas/alatyratal_seed.sql"), ddl).unwrap();
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({
                    "ok": true,
                    "edition": "PUBLIC_CLEANROOM_SEED",
                    "initialized_dir": dir,
                    "zero_pii": true
                }))
                .unwrap()
            );
        }
        "mcp-stdio" | "mcp" => run_mcp_stdio(),
        other => {
            eprintln!("Unknown subcommand '{other}'");
            print_usage();
            process::exit(2);
        }
    }
}
