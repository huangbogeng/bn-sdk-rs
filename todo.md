# 核心功能模块

1. **下单 (New Order)**
2. **撤单 (Cancel Order)**
3. **查询订单 (Query Order)**
4. **查询账户余额/持仓 (Account Information)**

---

## 进度汇报

### 1. 行情模块 (Market Data)

| 功能 | 状态 | 官方文档对齐情况 | 备注 |
| --- | --- | --- | --- |
| **WebSocket 连接** | ✅ 完成 | 支持 Spot/Futures 自动切换 | Base URL 已对齐 |
| **AggTrade (归集交易)** | ✅ 完成 | 字段对齐 `aggTrade` 流 | - |
| **Kline (K线)** | ✅ 完成 | 字段对齐 `kline` 流 | - |
| **Depth (深度)** | ⏳ 待办 | 尚未接入 | - |
| **Symbol Info (交易对信息)** | ✅ 完成 | 对应 `exchangeInfo` 接口 | 支持市场类型和精度查询 |

### 2. 交易模块 (Trade & Account)

| 功能 | 状态 | 官方文档对齐情况 | 备注 |
| --- | --- | --- | --- |
| **签名鉴权** | ✅ 完成 | HMAC-SHA256 签名算法对齐 | 安全验证核心已通过 |
| **下单接口** | ✅ 完成 | 对应 `POST /fapi/v1/order` | 支持 LIMIT/MARKET 等多种类型 |
| **撤单接口** | ✅ 完成 | 对应 `DELETE /fapi/v1/order` | 支持 orderId/clientOrderId |
| **查询订单** | ⏳ 待办 | 对应 `GET /fapi/v1/order` | 尚未实现 |
| **账户查询** | ✅ 完成 | 对应 `GET /fapi/v2/balance` | 余额查询已实现 |
| **持仓查询** | ⏳ 待办 | 对应 `GET /fapi/v2/positionRisk` | 尚未实现 |
