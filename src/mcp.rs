use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{ServerCapabilities, ServerInfo},
    schemars, tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;

fn spawn_cli(args: &[&str]) -> String {
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => return e.to_string(),
    };
    match std::process::Command::new(exe).args(["-o", "json"]).args(args).output() {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
            if !stdout.is_empty() { stdout } else { String::from_utf8_lossy(&out.stderr).into_owned() }
        }
        Err(e) => e.to_string(),
    }
}

// ── Param types ───────────────────────────────────────────────────────────────

#[derive(Deserialize, JsonSchema)]
struct MarketsListParams {
    active: Option<bool>,
    closed: Option<bool>,
    #[schemars(description = "Max results (default 25)")]
    limit: Option<i32>,
    offset: Option<i32>,
    #[schemars(description = "Sort field e.g. volume_num")]
    order: Option<String>,
    ascending: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
struct IdParam {
    id: String,
}

#[derive(Deserialize, JsonSchema)]
struct SearchParams {
    query: String,
    limit: Option<i32>,
}

#[derive(Deserialize, JsonSchema)]
struct EventsListParams {
    active: Option<bool>,
    closed: Option<bool>,
    limit: Option<i32>,
    offset: Option<i32>,
    order: Option<String>,
    ascending: Option<bool>,
    #[schemars(description = "Filter by tag slug e.g. politics")]
    tag: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
struct TokenParam {
    token_id: String,
}

#[derive(Deserialize, JsonSchema)]
struct TokenSideParam {
    token_id: String,
    #[schemars(description = "buy or sell")]
    side: String,
}

#[derive(Deserialize, JsonSchema)]
struct TokensSideParam {
    #[schemars(description = "Comma-separated token IDs")]
    token_ids: String,
    #[schemars(description = "buy or sell")]
    side: String,
}

#[derive(Deserialize, JsonSchema)]
struct ConditionIdParam {
    condition_id: String,
}

#[derive(Deserialize, JsonSchema)]
struct CursorParam {
    cursor: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
struct PriceHistoryParams {
    token_id: String,
    #[schemars(description = "1m, 1h, 6h, 1d, 1w, max")]
    interval: String,
    fidelity: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
struct AddressParams {
    #[schemars(description = "Wallet address (0x...)")]
    address: String,
    limit: Option<i32>,
    offset: Option<i32>,
}

#[derive(Deserialize, JsonSchema)]
struct AddressParam {
    address: String,
}

#[derive(Deserialize, JsonSchema)]
struct LeaderboardParams {
    #[schemars(description = "day, week, month, all")]
    period: Option<String>,
    #[schemars(description = "pnl or vol")]
    order_by: Option<String>,
    limit: Option<i32>,
    offset: Option<i32>,
}

#[derive(Deserialize, JsonSchema)]
struct VolumeParam {
    #[schemars(description = "Event ID")]
    id: u64,
}

// ── Server ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
struct McpServer {
    tool_router: ToolRouter<Self>,
}

impl McpServer {
    fn new() -> Self {
        Self { tool_router: Self::tool_router() }
    }
}

#[tool_router]
impl McpServer {
    #[tool(description = "List Polymarket markets with optional filters")]
    async fn markets_list(&self, Parameters(p): Parameters<MarketsListParams>) -> String {
        let mut args = vec!["markets", "list"];
        let limit_s; let offset_s; let order_s;
        if let Some(v) = p.active { if v { args.push("--active=true"); } else { args.push("--active=false"); } }
        if let Some(v) = p.closed { if v { args.push("--closed=true"); } else { args.push("--closed=false"); } }
        if let Some(v) = p.limit { limit_s = format!("--limit={v}"); args.push(&limit_s); }
        if let Some(v) = p.offset { offset_s = format!("--offset={v}"); args.push(&offset_s); }
        if let Some(ref v) = p.order { order_s = format!("--order={v}"); args.push(&order_s); }
        if p.ascending == Some(true) { args.push("--ascending"); }
        spawn_cli(&args)
    }

    #[tool(description = "Get a single Polymarket market by ID or slug")]
    async fn markets_get(&self, Parameters(p): Parameters<IdParam>) -> String {
        spawn_cli(&["markets", "get", &p.id])
    }

    #[tool(description = "Search Polymarket markets")]
    async fn markets_search(&self, Parameters(p): Parameters<SearchParams>) -> String {
        let mut args = vec!["markets", "search", p.query.as_str()];
        let limit_s;
        if let Some(v) = p.limit { limit_s = format!("--limit={v}"); args.push(&limit_s); }
        spawn_cli(&args)
    }

    #[tool(description = "List Polymarket events with optional filters")]
    async fn events_list(&self, Parameters(p): Parameters<EventsListParams>) -> String {
        let mut args = vec!["events", "list"];
        let limit_s; let offset_s; let order_s; let tag_s;
        if let Some(v) = p.active { if v { args.push("--active=true"); } else { args.push("--active=false"); } }
        if let Some(v) = p.closed { if v { args.push("--closed=true"); } else { args.push("--closed=false"); } }
        if let Some(v) = p.limit { limit_s = format!("--limit={v}"); args.push(&limit_s); }
        if let Some(v) = p.offset { offset_s = format!("--offset={v}"); args.push(&offset_s); }
        if let Some(ref v) = p.order { order_s = format!("--order={v}"); args.push(&order_s); }
        if p.ascending == Some(true) { args.push("--ascending"); }
        if let Some(ref v) = p.tag { tag_s = format!("--tag={v}"); args.push(&tag_s); }
        spawn_cli(&args)
    }

    #[tool(description = "Get a single Polymarket event by ID or slug")]
    async fn events_get(&self, Parameters(p): Parameters<IdParam>) -> String {
        spawn_cli(&["events", "get", &p.id])
    }

    #[tool(description = "Get price for a token on the CLOB")]
    async fn clob_price(&self, Parameters(p): Parameters<TokenSideParam>) -> String {
        spawn_cli(&["clob", "price", &p.token_id, "--side", &p.side])
    }

    #[tool(description = "Get prices for multiple tokens (batch)")]
    async fn clob_batch_prices(&self, Parameters(p): Parameters<TokensSideParam>) -> String {
        spawn_cli(&["clob", "batch-prices", &p.token_ids, "--side", &p.side])
    }

    #[tool(description = "Get midpoint price for a token")]
    async fn clob_midpoint(&self, Parameters(p): Parameters<TokenParam>) -> String {
        spawn_cli(&["clob", "midpoint", &p.token_id])
    }

    #[tool(description = "Get bid-ask spread for a token")]
    async fn clob_spread(&self, Parameters(p): Parameters<TokenParam>) -> String {
        spawn_cli(&["clob", "spread", &p.token_id])
    }

    #[tool(description = "Get order book for a token")]
    async fn clob_book(&self, Parameters(p): Parameters<TokenParam>) -> String {
        spawn_cli(&["clob", "book", &p.token_id])
    }

    #[tool(description = "Get last trade price for a token")]
    async fn clob_last_trade(&self, Parameters(p): Parameters<TokenParam>) -> String {
        spawn_cli(&["clob", "last-trade", &p.token_id])
    }

    #[tool(description = "Get price history for a token")]
    async fn clob_price_history(&self, Parameters(p): Parameters<PriceHistoryParams>) -> String {
        let mut args = vec!["clob", "price-history", p.token_id.as_str(), "--interval", p.interval.as_str()];
        let fidelity_s;
        if let Some(v) = p.fidelity { fidelity_s = format!("--fidelity={v}"); args.push(&fidelity_s); }
        spawn_cli(&args)
    }

    #[tool(description = "Get CLOB market info by condition ID")]
    async fn clob_market(&self, Parameters(p): Parameters<ConditionIdParam>) -> String {
        spawn_cli(&["clob", "market", &p.condition_id])
    }

    #[tool(description = "List CLOB markets")]
    async fn clob_markets(&self, Parameters(p): Parameters<CursorParam>) -> String {
        let mut args = vec!["clob", "markets"];
        let cursor_s;
        if let Some(ref v) = p.cursor { cursor_s = format!("--cursor={v}"); args.push(&cursor_s); }
        spawn_cli(&args)
    }

    #[tool(description = "Get open positions for a wallet address")]
    async fn data_positions(&self, Parameters(p): Parameters<AddressParams>) -> String {
        let mut args = vec!["data", "positions", p.address.as_str()];
        let limit_s; let offset_s;
        if let Some(v) = p.limit { limit_s = format!("--limit={v}"); args.push(&limit_s); }
        if let Some(v) = p.offset { offset_s = format!("--offset={v}"); args.push(&offset_s); }
        spawn_cli(&args)
    }

    #[tool(description = "Get trade history for a wallet address")]
    async fn data_trades(&self, Parameters(p): Parameters<AddressParams>) -> String {
        let mut args = vec!["data", "trades", p.address.as_str()];
        let limit_s; let offset_s;
        if let Some(v) = p.limit { limit_s = format!("--limit={v}"); args.push(&limit_s); }
        if let Some(v) = p.offset { offset_s = format!("--offset={v}"); args.push(&offset_s); }
        spawn_cli(&args)
    }

    #[tool(description = "Get total position value for a wallet address")]
    async fn data_value(&self, Parameters(p): Parameters<AddressParam>) -> String {
        spawn_cli(&["data", "value", &p.address])
    }

    #[tool(description = "Trader leaderboard")]
    async fn data_leaderboard(&self, Parameters(p): Parameters<LeaderboardParams>) -> String {
        let mut args = vec!["data", "leaderboard"];
        let period_s; let order_s; let limit_s; let offset_s;
        if let Some(ref v) = p.period { period_s = format!("--period={v}"); args.push(&period_s); }
        if let Some(ref v) = p.order_by { order_s = format!("--order-by={v}"); args.push(&order_s); }
        if let Some(v) = p.limit { limit_s = format!("--limit={v}"); args.push(&limit_s); }
        if let Some(v) = p.offset { offset_s = format!("--offset={v}"); args.push(&offset_s); }
        spawn_cli(&args)
    }

    #[tool(description = "Get live volume for an event")]
    async fn data_volume(&self, Parameters(p): Parameters<VolumeParam>) -> String {
        spawn_cli(&["data", "volume", &p.id.to_string()])
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for McpServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
    }
}

pub async fn run() -> anyhow::Result<()> {
    let transport = (tokio::io::stdin(), tokio::io::stdout());
    let _server = McpServer::new().serve(transport).await?;
    _server.waiting().await?;
    Ok(())
}
