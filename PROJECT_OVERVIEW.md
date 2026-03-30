# BN-SDK-RS 项目概览

## 1. 项目结构

本项目是一个基于 Rust 的 Binance 交易 SDK，采用多 crate 工作区（workspace）结构，各模块职责分离清晰：

```
bn-sdk-rs/
├── Cargo.toml          # 工作区根配置
├── Cargo.lock
├── crates/
│   ├── bn-core/        # 核心数据结构定义
│   ├── bn-market/      # 行情数据模块
│   ├── bn-network/     # 网络通信模块
│   ├── bn-trade/       # 交易功能模块
│   └── bn-strategy/    # 策略引擎模块
└── examples/
    └── subscribe.rs    # 行情订阅示例
```

## 2. 核心模块说明

### 2.1 bn-core

- **功能**：定义所有核心数据结构
- **关键类型**：
  - `MarketType`：市场类型（Spot, UsdFutures, CoinFutures）
  - `AggTrade`：归集交易数据
  - `Kline`：K线数据
  - `MarketData`：市场数据枚举
  - `MarketEvent`：Disruptor 事件结构

### 2.2 bn-market

- **功能**：处理 WebSocket 行情数据订阅
- **关键特性**：
  - 支持 Spot、USD-M Futures、COIN-M Futures 三种市场
  - 通过 `start_market_producer` 启动行情生产者
  - 实现 `MarketPublisher` trait 用于发布行情数据
  - 支持 AggTrade 和 Kline 两种数据流

### 2.3 bn-network

- **功能**：提供底层网络通信能力
- **关键模块**：
  - `ws.rs`：WebSocket 连接管理，支持代理和 TLS
  - `rest.rs`：REST API 客户端，支持签名
  - `signer.rs`：HMAC-SHA256 签名实现
  - `config.rs`：网络配置结构

### 2.4 bn-trade

- **功能**：实现交易相关功能
- **关键接口**：
  - `TradeApi`：交易 API 封装
  - `new_order`：下单
  - `cancel_order`：撤单
  - `get_balance`：查询余额

### 2.5 bn-strategy

- **功能**：策略引擎框架
- **关键组件**：
  - `StrategyEngine`：策略处理核心
  - `process_event`：事件处理函数

## 3. 关键技术栈

- **异步处理**：使用 `disruptor` 实现高性能事件队列
- **网络通信**：
  - WebSocket：`tungstenite`
  - REST：`ureq`
  - TLS：`rustls`
  - 代理：`socks`
- **序列化**：`serde`
- **日志**：`log` + `env_logger`
- **错误处理**：`anyhow`

## 4. 模块间交互

```mermaid
graph TD
    A[bn-market] -->|WebSocket| B(bn-network)
    C[bn-trade] -->|REST| B
    D[bn-strategy] -->|消费事件| E[Disruptor]
    A -->|发布事件| E
```

## 5. 当前功能状态

根据 `todo.md` 文件，项目已完成以下功能：

- **行情模块**：
  - WebSocket 连接（支持 Spot/Futures）
  - AggTrade 数据流
  - Kline 数据流
  - 签名鉴权（HMAC-SHA256）

- **交易模块**：
  - 下单接口（支持 LIMIT/MARKET 等类型）
  - 撤单接口
  - 账户余额查询

待完善功能：
- Depth (深度) 数据流接入
- 位置风险查询（Positions）

## 6. 使用示例

项目提供了 `examples/subscribe.rs` 示例，展示了如何：

1. 创建 Disruptor 事件环
2. 启动多个市场行情生产者
3. 处理 AggTrade 和 Kline 事件

## 7. 开发建议

- **环境变量**：通过 `ALL_PROXY` 环境变量配置代理
- **日志级别**：使用 `RUST_LOG=info` 控制日志输出
- **测试**：可直接运行示例进行功能验证

```bash
# 运行行情订阅示例
cargo run --example subscribe
```
