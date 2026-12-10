use actix_web::{
    Error, HttpMessage,
    body::MessageBody,
    dev::{ServiceRequest, ServiceResponse},
    http::header::{HeaderName, HeaderValue},
    middleware::Next,
};
use uuid::Uuid;

tokio::task_local! {
    static TRACE_ID: String;
}

pub const TRACE_ID_HEADER: &str = "x-trace-id";

/// Assigns a request-scoped trace id, exposes it to error responses, and echoes it
/// in the `x-trace-id` response header.
pub async fn trace_middleware(
    req: ServiceRequest,
    next: Next<impl MessageBody>,
) -> Result<ServiceResponse<impl MessageBody>, Error> {
    let trace_id = Uuid::new_v4().to_string();
    req.extensions_mut().insert(TraceId(trace_id.clone()));

    let mut response = TRACE_ID.scope(trace_id.clone(), next.call(req)).await?;

    if let Ok(value) = HeaderValue::from_str(&trace_id) {
        response
            .headers_mut()
            .insert(HeaderName::from_static(TRACE_ID_HEADER), value);
    }

    Ok(response)
}

pub fn current() -> Option<String> {
    TRACE_ID.try_with(Clone::clone).ok()
}

#[derive(Debug, Clone)]
pub struct TraceId(pub String);
