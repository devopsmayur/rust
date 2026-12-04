use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Html,
    routing::{get, post},
    Json, Router,
};
use payments_contracts::{ChargeRequest, Currency, Money, IDEMPOTENCY_HEADER};
use payments_service::charge::ChargeService;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

static NEXT_KEY: AtomicU64 = AtomicU64::new(1);

#[derive(Clone)]
struct AppState {
    svc: Arc<Mutex<ChargeService>>,
    /// charge_id -> remaining amount in minor units
    charges: Arc<Mutex<HashMap<String, i64>>>,
}

#[derive(Deserialize)]
struct ChargeBody {
    customer_id: String,
    amount: i64,
    currency: Currency,
}

#[derive(Serialize)]
struct ChargeOut {
    charge_id: String,
    fee_minor: i64,
    fee_display: String,
}

#[derive(Deserialize)]
struct RefundBody {
    charge_id: String,
    amount: i64,
}

#[derive(Serialize)]
struct RefundOut {
    charge_id: String,
    refunded: i64,
    remaining: i64,
}

async fn health() -> &'static str {
    "ok"
}

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn create_charge(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ChargeBody>,
) -> Result<Json<ChargeOut>, (StatusCode, String)> {
    let key = headers
        .get(IDEMPOTENCY_HEADER)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("auto-{}", NEXT_KEY.fetch_add(1, Ordering::SeqCst)));

    println!("charge request: customer={} amount={}", body.customer_id, body.amount);

    let req = ChargeRequest {
        idempotency_key: key,
        customer_id: body.customer_id,
        amount: Money { amount_minor: body.amount, currency: body.currency },
    };
    let resp = st
        .svc
        .lock()
        .unwrap()
        .charge(&req)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    st.charges.lock().unwrap().insert(resp.charge_id.clone(), req.amount.amount_minor);

    Ok(Json(ChargeOut {
        fee_display: format!("{:.2}", resp.fee_minor as f64 / 100.0),
        fee_minor: resp.fee_minor,
        charge_id: resp.charge_id,
    }))
}

async fn create_refund(State(st): State<AppState>, Json(b): Json<RefundBody>) -> Json<RefundOut> {
    let mut charges = st.charges.lock().unwrap();
    let remaining = charges.get(&b.charge_id).copied().unwrap_or(0) - b.amount;
    charges.insert(b.charge_id.clone(), remaining);
    Json(RefundOut { charge_id: b.charge_id, refunded: b.amount, remaining })
}

#[tokio::main]
async fn main() {
    let state = AppState {
        svc: Arc::new(Mutex::new(ChargeService::new())),
        charges: Arc::new(Mutex::new(HashMap::new())),
    };
    let app = Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/charges", post(create_charge))
        .route("/refunds", post(create_refund))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("listening on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

const INDEX_HTML: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><title>Payments Demo</title>
<style>body{font-family:sans-serif;max-width:640px;margin:2rem auto}label{display:block;margin:.5rem 0}pre{background:#eee;padding:1rem}</style>
</head><body>
<h1>Payments Demo</h1>
<h2>Create charge</h2>
<form id="charge">
  <label>Customer id <input name="customer_id" value="cus_123456"></label>
  <label>Amount (minor units) <input name="amount" type="number" value="1000"></label>
  <label>Currency <select name="currency"><option>USD</option><option>EUR</option><option>GBP</option><option>JPY</option></select></label>
  <label>Idempotency-Key <input name="key" placeholder="(leave empty to test)"></label>
  <button type="submit">Charge</button>
</form>
<h2>Refund</h2>
<form id="refund">
  <label>Charge id <input name="charge_id" value="ch_1"></label>
  <label>Amount (minor units) <input name="amount" type="number" value="500"></label>
  <button type="submit">Refund</button>
</form>
<h2>Result</h2>
<pre id="out">(no request yet)</pre>
<script>
const out = document.getElementById('out');
async function send(url, body, headers) {
  const r = await fetch(url, {method:'POST', headers:Object.assign({'Content-Type':'application/json'}, headers||{}), body:JSON.stringify(body)});
  out.textContent = r.status + ' ' + (await r.text());
}
document.getElementById('charge').addEventListener('submit', e => {
  e.preventDefault(); const f = new FormData(e.target);
  const h = f.get('key') ? {'Idempotency-Key': f.get('key')} : {};
  send('/charges', {customer_id:f.get('customer_id'), amount:Number(f.get('amount')), currency:f.get('currency')}, h);
});
document.getElementById('refund').addEventListener('submit', e => {
  e.preventDefault(); const f = new FormData(e.target);
  send('/refunds', {charge_id:f.get('charge_id'), amount:Number(f.get('amount'))});
});
</script></body></html>"#;
