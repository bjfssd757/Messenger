use crate::node::init_node;

mod identity;
mod node;
mod rpc_client;
mod rpc_server;
mod storage;

#[ockam::node]
async fn main(ctx: &Context) -> ockam::Result<()> {
    let (identity, conn) = init_node(
        &ctx,
        core::concat!(
            std::env::var("OCKMA_RELAY_ADDR"),
            ":",
            std::env::var("OCKMA_RELAY_PORT")
        ),
    )
    .await?;
}
