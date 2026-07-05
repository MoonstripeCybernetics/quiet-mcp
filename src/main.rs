use quiet_mcp::CyberForestBath;
use rmcp::{transport::stdio, ServiceExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let server = CyberForestBath::new().serve(stdio()).await?;
    server.waiting().await?;
    Ok(())
}
