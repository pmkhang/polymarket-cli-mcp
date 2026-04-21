use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{ServerCapabilities, ServerInfo},
    schemars, tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;
use std::collections::HashMap;
use once_cell::sync::Lazy;

static LEAGUE_SERIES_MAP: Lazy<HashMap<&'static str, &'static str>> = Lazy::new(|| {
    let mut m = HashMap::new();
    // Football/Soccer
    m.insert("epl", "10188");
    m.insert("premier league", "10188");
    m.insert("english premier league", "10188");
    m.insert("lal", "10193");
    m.insert("la liga", "10193");
    m.insert("laliga", "10193");
    m.insert("bun", "10194");
    m.insert("bundesliga", "10194");
    m.insert("sea", "10203");
    m.insert("serie a", "10203");
    m.insert("fl1", "10195");
    m.insert("ligue 1", "10195");
    m.insert("ucl", "10204");
    m.insert("champions league", "10204");
    m.insert("uel", "10209");
    m.insert("europa league", "10209");
    m.insert("mls", "10189");
    // Basketball
    m.insert("nba", "10345");
    m.insert("wnba", "10105");
    m.insert("euroleague", "10371");
    // American Football
    m.insert("nfl", "10187");
    m.insert("cfb", "10210");
    // Baseball
    m.insert("mlb", "3");
    // Hockey
    m.insert("nhl", "10346");
    // Cricket
    m.insert("ipl", "44");
    m.insert("t20", "10445");
    // Tennis
    m.insert("atp", "10365");
    m.insert("wta", "10366");
    // Esports
    m.insert("lol", "10311");
    m.insert("dota2", "10309");
    m.insert("cs2", "10310");
    m.insert("valorant", "10369");
    m.insert("val", "10369");
    m
});

fn lookup_series_id(league: &str) -> Option<&'static str> {
    let normalized = league.trim().to_lowercase();
    LEAGUE_SERIES_MAP.get(normalized.as_str()).copied()
}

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
    active: Option<bool>,
    closed: Option<bool>,
    #[schemars(description = "Limit the final number of output markets")]
    max_results: Option<usize>,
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
struct SportsUpcomingParams {
    #[schemars(description = "League name or sport code (e.g., 'Premier League', 'epl', 'LaLiga', 'lal')")]
    league: String,
    #[schemars(description = "Max number of upcoming matches to return (default 5)")]
    limit: Option<i32>,
    #[schemars(description = "Filter by active status (default true)")]
    active: Option<bool>,
    #[schemars(description = "Filter by closed status (default false)")]
    closed: Option<bool>,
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
        let output = spawn_cli(&args).await;
        
        if p.active.is_none() && p.closed.is_none() && p.max_results.is_none() {
            return output;
        }

        if let Ok(mut markets) = serde_json::from_str::<Vec<serde_json::Value>>(&output) {
            if let Some(active) = p.active {
                markets.retain(|m| m.get("active").and_then(|v| v.as_bool()) == Some(active));
            }
            if let Some(closed) = p.closed {
                markets.retain(|m| m.get("closed").and_then(|v| v.as_bool()) == Some(closed));
            }
            if let Some(max) = p.max_results {
                markets.truncate(max);
            }
            if let Ok(filtered) = serde_json::to_string_pretty(&markets) {
                return filtered;
            }
        }
        
        output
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

    #[tool(description = "List available sports and their series IDs")]
    async fn sports_list(&self) -> String {
        spawn_cli(&vec!["sports".into(), "list".into()]).await
    }

    #[tool(description = "Get upcoming matches for a specific league/sport. Returns only active matches that haven't started yet, sorted by most recent date first.")]
    async fn sports_upcoming_matches(&self, Parameters(p): Parameters<SportsUpcomingParams>) -> String {
        let series_id = match lookup_series_id(&p.league) {
            Some(id) => id,
            None => return format!(r#"{{"error": "League '{}' not found. Use sports_list to see available leagues."}}"#, p.league),
        };

        let output = spawn_cli(&["series".into(), "get".into(), series_id.to_string()]).await;

        let series: serde_json::Value = match serde_json::from_str(&output) {
            Ok(v) => v,
            Err(_) => return output,
        };

        let mut events = match series.get("events").and_then(|e| e.as_array()) {
            Some(arr) => arr.clone(),
            None => return output,
        };

        let now = chrono::Utc::now();
        let active_filter = p.active.unwrap_or(true);
        let closed_filter = p.closed.unwrap_or(false);

        events.retain(|e| {
            // Must match active/closed filters
            if e.get("active").and_then(|v| v.as_bool()) != Some(active_filter) { return false; }
            if e.get("closed").and_then(|v| v.as_bool()) != Some(closed_filter) { return false; }
            // startTime must be in the future (upcoming only)
            if let Some(start_str) = e.get("startTime").and_then(|v| v.as_str()) {
                if let Ok(start) = chrono::DateTime::parse_from_rfc3339(start_str) {
                    return start.with_timezone(&chrono::Utc) > now;
                }
            }
            // endDate must be in the future
            if let Some(end_str) = e.get("endDate").and_then(|v| v.as_str()) {
                if let Ok(end) = chrono::DateTime::parse_from_rfc3339(end_str) {
                    return end.with_timezone(&chrono::Utc) > now;
                }
            }
            false
        });

        // Sort ascending by startTime (soonest first)
        events.sort_by(|a, b| {
            let a_date = a.get("startTime").and_then(|v| v.as_str())
                .or_else(|| a.get("endDate").and_then(|v| v.as_str()))
                .unwrap_or("");
            let b_date = b.get("startTime").and_then(|v| v.as_str())
                .or_else(|| b.get("endDate").and_then(|v| v.as_str()))
                .unwrap_or("");
            a_date.cmp(b_date)
        });

        let limit = p.limit.unwrap_or(5) as usize;
        events.truncate(limit);

        serde_json::to_string_pretty(&events).unwrap_or_else(|_| output)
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
