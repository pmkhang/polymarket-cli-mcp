use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{ServerCapabilities, ServerInfo},
    schemars, tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;

async fn spawn_cli(args: &[String]) -> String {
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => return e.to_string(),
    };
    match tokio::process::Command::new(exe).args(["-o", "json"]).args(args).output().await {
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
        let mut args: Vec<String> = vec!["markets".into(), "list".into()];
        if let Some(v) = p.active { args.push(format!("--active={v}")); }
        if let Some(v) = p.closed { args.push(format!("--closed={v}")); }
        if let Some(v) = p.limit { args.push(format!("--limit={v}")); }
        if let Some(v) = p.offset { args.push(format!("--offset={v}")); }
        if let Some(ref v) = p.order { args.push(format!("--order={v}")); }
        if p.ascending == Some(true) { args.push("--ascending".into()); }
        spawn_cli(&args).await
    }

    #[tool(description = "Get a single Polymarket market by ID or slug")]
    async fn markets_get(&self, Parameters(p): Parameters<IdParam>) -> String {
        spawn_cli(&vec!["markets".into(), "get".into(), p.id]).await
    }

    #[tool(description = "Search Polymarket markets")]
    async fn markets_search(&self, Parameters(p): Parameters<SearchParams>) -> String {
        let mut args: Vec<String> = vec!["markets".into(), "search".into(), p.query];
        if let Some(v) = p.limit { args.push(format!("--limit={v}")); }
        spawn_cli(&args).await
    }

    #[tool(description = "List Polymarket events with optional filters")]
    async fn events_list(&self, Parameters(p): Parameters<EventsListParams>) -> String {
        let mut args: Vec<String> = vec!["events".into(), "list".into()];
        if let Some(v) = p.active { args.push(format!("--active={v}")); }
        if let Some(v) = p.closed { args.push(format!("--closed={v}")); }
        if let Some(v) = p.limit { args.push(format!("--limit={v}")); }
        if let Some(v) = p.offset { args.push(format!("--offset={v}")); }
        if let Some(ref v) = p.order { args.push(format!("--order={v}")); }
        if p.ascending == Some(true) { args.push("--ascending".into()); }
        if let Some(ref v) = p.tag { args.push(format!("--tag={v}")); }
        spawn_cli(&args).await
    }

    #[tool(description = "Get a single Polymarket event by ID or slug")]
    async fn events_get(&self, Parameters(p): Parameters<IdParam>) -> String {
        spawn_cli(&vec!["events".into(), "get".into(), p.id]).await
    }

    #[tool(description = "Get price for a token on the CLOB")]
    async fn clob_price(&self, Parameters(p): Parameters<TokenSideParam>) -> String {
        spawn_cli(&vec!["clob".into(), "price".into(), p.token_id, "--side".into(), p.side]).await
    }

    #[tool(description = "Get prices for multiple tokens (batch)")]
    async fn clob_batch_prices(&self, Parameters(p): Parameters<TokensSideParam>) -> String {
        spawn_cli(&vec!["clob".into(), "batch-prices".into(), p.token_ids, "--side".into(), p.side]).await
    }

    #[tool(description = "Get midpoint price for a token")]
    async fn clob_midpoint(&self, Parameters(p): Parameters<TokenParam>) -> String {
        spawn_cli(&vec!["clob".into(), "midpoint".into(), p.token_id]).await
    }

    #[tool(description = "Get bid-ask spread for a token")]
    async fn clob_spread(&self, Parameters(p): Parameters<TokenParam>) -> String {
        spawn_cli(&vec!["clob".into(), "spread".into(), p.token_id]).await
    }

    #[tool(description = "Get order book for a token")]
    async fn clob_book(&self, Parameters(p): Parameters<TokenParam>) -> String {
        spawn_cli(&vec!["clob".into(), "book".into(), p.token_id]).await
    }

    #[tool(description = "Get last trade price for a token")]
    async fn clob_last_trade(&self, Parameters(p): Parameters<TokenParam>) -> String {
        spawn_cli(&vec!["clob".into(), "last-trade".into(), p.token_id]).await
    }

    #[tool(description = "Get price history for a token")]
    async fn clob_price_history(&self, Parameters(p): Parameters<PriceHistoryParams>) -> String {
        let mut args: Vec<String> = vec!["clob".into(), "price-history".into(), p.token_id, "--interval".into(), p.interval];
        if let Some(v) = p.fidelity { args.push(format!("--fidelity={v}")); }
        spawn_cli(&args).await
    }

    #[tool(description = "Get CLOB market info by condition ID")]
    async fn clob_market(&self, Parameters(p): Parameters<ConditionIdParam>) -> String {
        spawn_cli(&vec!["clob".into(), "market".into(), p.condition_id]).await
    }

    #[tool(description = "List CLOB markets")]
    async fn clob_markets(&self, Parameters(p): Parameters<CursorParam>) -> String {
        let mut args: Vec<String> = vec!["clob".into(), "markets".into()];
        if let Some(ref v) = p.cursor { args.push(format!("--cursor={v}")); }
        spawn_cli(&args).await
    }

    #[tool(description = "Get open positions for a wallet address")]
    async fn data_positions(&self, Parameters(p): Parameters<AddressParams>) -> String {
        let mut args: Vec<String> = vec!["data".into(), "positions".into(), p.address];
        if let Some(v) = p.limit { args.push(format!("--limit={v}")); }
        if let Some(v) = p.offset { args.push(format!("--offset={v}")); }
        spawn_cli(&args).await
    }

    #[tool(description = "Get trade history for a wallet address")]
    async fn data_trades(&self, Parameters(p): Parameters<AddressParams>) -> String {
        let mut args: Vec<String> = vec!["data".into(), "trades".into(), p.address];
        if let Some(v) = p.limit { args.push(format!("--limit={v}")); }
        if let Some(v) = p.offset { args.push(format!("--offset={v}")); }
        spawn_cli(&args).await
    }

    #[tool(description = "Get total position value for a wallet address")]
    async fn data_value(&self, Parameters(p): Parameters<AddressParam>) -> String {
        spawn_cli(&vec!["data".into(), "value".into(), p.address]).await
    }

    #[tool(description = "Trader leaderboard")]
    async fn data_leaderboard(&self, Parameters(p): Parameters<LeaderboardParams>) -> String {
        let mut args: Vec<String> = vec!["data".into(), "leaderboard".into()];
        if let Some(ref v) = p.period { args.push(format!("--period={v}")); }
        if let Some(ref v) = p.order_by { args.push(format!("--order-by={v}")); }
        if let Some(v) = p.limit { args.push(format!("--limit={v}")); }
        if let Some(v) = p.offset { args.push(format!("--offset={v}")); }
        spawn_cli(&args).await
    }

    #[tool(description = "Get live volume for an event")]
    async fn data_volume(&self, Parameters(p): Parameters<VolumeParam>) -> String {
        spawn_cli(&vec!["data".into(), "volume".into(), p.id.to_string()]).await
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
