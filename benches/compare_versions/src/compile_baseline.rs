#![allow(unused)]

pub(crate) struct ServiceConfig {
    pub(crate) id: u32,
    pub(crate) name: String,
    pub(crate) enabled: bool,
    pub(crate) retries: u8,
    pub(crate) ratio: f64,
}

pub(crate) struct NetworkEndpoint {
    pub(crate) host: String,
    pub(crate) port: u16,
    pub(crate) secure: bool,
    pub(crate) region: String,
    pub(crate) zone: String,
    pub(crate) timeout_ms: u32,
}

pub(crate) struct RequestMetrics {
    pub(crate) method: String,
    pub(crate) path: String,
    pub(crate) status: u16,
    pub(crate) bytes: u64,
    pub(crate) latency_us: u32,
}

pub(crate) struct Deployment {
    pub(crate) config: ServiceConfig,
    pub(crate) endpoint: NetworkEndpoint,
    pub(crate) metrics: RequestMetrics,
}

pub(crate) enum Payload {
    Primary { deployment: Deployment },
    Fallback {
        endpoint: NetworkEndpoint,
        reason: String,
        code: u16,
    },
}

pub(crate) struct TelemetryRecord {
    pub(crate) trace_id: String,
    pub(crate) user_id: u64,
    pub(crate) source: String,
    pub(crate) attempt: u8,
    pub(crate) payload: Payload,
    pub(crate) checksum: u64,
    pub(crate) finished: bool,
}

pub(crate) struct BenchmarkMessage {
    pub(crate) version: u16,
    pub(crate) environment: String,
    pub(crate) record: TelemetryRecord,
    pub(crate) signature: String,
}

fn main() {}
