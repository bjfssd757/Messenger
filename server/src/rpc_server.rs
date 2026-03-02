use crate::node::{Node, NodeState};
use std::{collections::HashMap, sync::RwLock};

pub async fn spawn_grpc_server(addr: &str, identity: Identity, is_admin: bool, name: String) {
    let state = NodeState {
        name,
        peers: HashMap::new(),
        is_admin,
    };

    let node = Arc::new(RwLock::new(Node {
        state: state.clone(),
    }));

    identity
        .create_tcp_outlet("grpc-outlet", addr, TcpOutgoingOptions::new())
        .await?;

    tokio::spawn(async move {
        Server::builder()
            .add_service(NetworkNodeServer::new(node))
            .serve(addr.parse().unwrap())
            .await
            .unwrap();
    });
}
