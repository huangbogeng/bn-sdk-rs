use bn_network::RestClient;
use serde::{Deserialize, Serialize};
use anyhow::Result;

// Request/Response Models

#[derive(Debug, Serialize, Clone)]
pub enum OrderSide {
    BUY,
    SELL,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OrderType {
    LIMIT,
    MARKET,
    STOP,
    #[serde(rename = "STOP_MARKET")]
    StopMarket,
    #[serde(rename = "TAKE_PROFIT")]
    TakeProfit,
    #[serde(rename = "TAKE_PROFIT_MARKET")]
    TakeProfitMarket,
    // ... others
}

#[derive(Debug, Serialize, Clone)]
pub enum TimeInForce {
    GTC,
    IOC,
    FOK,
    GTX,
}

#[derive(Debug, Clone)]
pub struct OrderRequest {
    pub symbol: String,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub quantity: f64,
    pub price: Option<f64>,
    pub time_in_force: Option<TimeInForce>,
    pub reduce_only: Option<bool>,
    pub new_client_order_id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderResponse {
    pub order_id: i64,
    pub symbol: String,
    pub status: String,
    pub client_order_id: String,
    pub price: String,
    pub avg_price: String,
    pub orig_qty: String,
    pub executed_qty: String,
    pub cum_quote: String,
    pub time_in_force: String,
    pub r#type: String,
    pub side: String,
    // ...
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountBalance {
    pub asset: String,
    pub balance: String,
    pub cross_wallet_balance: String,
    pub cross_un_pnl: String,
    pub available_balance: String,
    // ...
}

pub struct TradeApi {
    client: RestClient,
}

impl TradeApi {
    pub fn new(client: RestClient) -> Self {
        TradeApi { client }
    }

    /// Place a new order
    /// POST /fapi/v1/order
    pub fn new_order(&self, req: OrderRequest) -> Result<OrderResponse> {
        let mut params = vec![
            ("symbol".to_string(), req.symbol),
            ("side".to_string(), format!("{:?}", req.side)),
            // OrderType serialization will handle rename?
            // format!("{:?}") uses Debug impl.
            // If we use serde_json::to_string(&req.order_type), we get "STOP_MARKET".
            // But here we need a simple string.
            // Best way: implement Display or a helper.
            // Or rely on Debug if it matches API.
            // Debug for StopMarket is "StopMarket". API needs "STOP_MARKET".
            // So we should fix Debug or use a helper.
            // Let's use serde_json to get the correct string representation.
        ];
        
        // Fix OrderType serialization for params
        let type_str = serde_json::to_string(&req.order_type)?.replace("\"", "");
        params.push(("type".to_string(), type_str));
        
        params.push(("quantity".to_string(), req.quantity.to_string()));

        if let Some(p) = req.price {
            params.push(("price".to_string(), p.to_string()));
        }
        if let Some(tif) = req.time_in_force {
            params.push(("timeInForce".to_string(), format!("{:?}", tif)));
        }
        if let Some(ro) = req.reduce_only {
            params.push(("reduceOnly".to_string(), ro.to_string()));
        }
        if let Some(id) = req.new_client_order_id {
            params.push(("newClientOrderId".to_string(), id));
        }

        self.client.post("/fapi/v1/order", params, true)
    }

    /// Cancel an order
    /// DELETE /fapi/v1/order
    pub fn cancel_order(&self, symbol: &str, order_id: Option<i64>, orig_client_order_id: Option<&str>) -> Result<OrderResponse> {
        let mut params = vec![
            ("symbol".to_string(), symbol.to_string()),
        ];

        if let Some(oid) = order_id {
            params.push(("orderId".to_string(), oid.to_string()));
        }
        if let Some(cid) = orig_client_order_id {
            params.push(("origClientOrderId".to_string(), cid.to_string()));
        }

        self.client.delete("/fapi/v1/order", params, true)
    }

    /// Get Account Balance
    /// GET /fapi/v2/balance
    // Note: v2/balance gives futures wallet balance. v2/account gives full account info including positions.
    pub fn get_balance(&self) -> Result<Vec<AccountBalance>> {
        self.client.get("/fapi/v2/balance", vec![], true)
    }
    
    // TODO: Get Position Risk (Positions)
}
