use sscanf::FromScanf;

// All numeric placeholders explicitly override their regex to `[0-9]+` (and `[0-9]+(?:\.[0-9]+)?`
// for f64) so that 0.4.4 (`\d`) and 0.5.0+/1.0.0 (`[0-9]`) compile and match identical regexes.

#[derive(Debug, FromScanf)]
#[sscanf("id={id:/[0-9]+/}|name={name}|enabled={enabled}|retries={retries:/[0-9]+/}|ratio={ratio:/[0-9]+(?:\\.[0-9]+)?/}")]
pub(crate) struct ServiceConfig {
    pub(crate) id: u32,
    pub(crate) name: String,
    pub(crate) enabled: bool,
    pub(crate) retries: u8,
    pub(crate) ratio: f64,
}

#[derive(Debug, FromScanf)]
#[sscanf("host={host};port={port:/[0-9]+/};secure={secure};region={region};zone={zone};timeout={timeout_ms:/[0-9]+/}")]
pub(crate) struct NetworkEndpoint {
    pub(crate) host: String,
    pub(crate) port: u16,
    pub(crate) secure: bool,
    pub(crate) region: String,
    pub(crate) zone: String,
    pub(crate) timeout_ms: u32,
}

#[derive(Debug, FromScanf)]
#[sscanf("method={method},path={path},status={status:/[0-9]+/},bytes={bytes:/[0-9]+/},latency={latency_us:/[0-9]+/}")]
pub(crate) struct RequestMetrics {
    pub(crate) method: String,
    pub(crate) path: String,
    pub(crate) status: u16,
    pub(crate) bytes: u64,
    pub(crate) latency_us: u32,
}

#[derive(Debug, FromScanf)]
#[sscanf("config<{config}> endpoint<{endpoint}> metrics<{metrics}>")]
pub(crate) struct Deployment {
    pub(crate) config: ServiceConfig,
    pub(crate) endpoint: NetworkEndpoint,
    pub(crate) metrics: RequestMetrics,
}

#[derive(Debug, FromScanf)]
pub(crate) enum Payload {
    #[sscanf("primary<{deployment}>")]
    Primary { deployment: Deployment },
    #[sscanf("fallback<{endpoint}> reason={reason} code={code:/[0-9]+/}")]
    Fallback {
        endpoint: NetworkEndpoint,
        reason: String,
        code: u16,
    },
}

#[derive(Debug, FromScanf)]
#[sscanf("trace={trace_id}|user={user_id:/[0-9]+/}|source={source}|attempt={attempt:/[0-9]+/}|payload<{payload}>|checksum={checksum:/[0-9]+/}|finished={finished}")]
pub(crate) struct TelemetryRecord {
    pub(crate) trace_id: String,
    pub(crate) user_id: u64,
    pub(crate) source: String,
    pub(crate) attempt: u8,
    pub(crate) payload: Payload,
    pub(crate) checksum: u64,
    pub(crate) finished: bool,
}

#[derive(Debug, FromScanf)]
#[sscanf("BEGIN::version={version:/[0-9]+/}::environment={environment}::record[{record}]::signature={signature}::END")]
pub(crate) struct BenchmarkMessage {
    pub(crate) version: u16,
    pub(crate) environment: String,
    pub(crate) record: TelemetryRecord,
    pub(crate) signature: String,
}
