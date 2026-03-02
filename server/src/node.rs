use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tonic::{Request, Response, Status, transport::Server};

pub mod network {
    tonic::include_proto!("network");
}

use network::{NetworkNode, NetworkNodeServer};
use ockam::{Context, TcpIncomingOptions, TcpOutgoingOptions};

pub struct NodeState {
    name: String,
    peers: HashMap<String, String>,
    is_admin: bool,
}

pub struct Node {
    state: Arc<RwLock<NodeState>>,
}

pub async fn init_node(ctx: &Context, relay: &str) -> ockam::Result {
    let identity = ockam::identity(&ctx).await?;
    let connection = ctx.connect_tcp(relay, TcpConnectionOptions::new()).await?;
    Ok((identity, connection))
}

// #[tonic::async_trait]
// impl NetworkNode for Node {
//     async fn join(&self, req: Request<JoinRequest>) -> Result<Response<JoinResponse>, Status> {
//         let r = req.into_inner();
//         let mut state = self.state.write().await;

//         if state.is_admin {
//             if state.peers.contains_key(&r.name) {
//                 return Ok(JoinResponse {
//                     accepted: false,
//                     reason: "Exists".into(),
//                 });
//             }

//             state.peers.insert(r.name.clone(), r.public_key);
//             println!("Admin: Added new member {}", r.name);
//             return Ok(JoinResponse {
//                 accepted: true,
//                 reason: "Welcome!".into(),
//             });
//         }

//         Err(Status::permission_denied("This node not an admin!"))
//     }

//     async fn propose_change(
//         &self,
//         req: Request<ChangeRequest>,
//     ) -> Result<Response<ChangeResponse>, Status> {
//         if self.is_admin {
//             println!("Admin is checking changes..."); // TODO: Check changes
//             Ok(Response::new(ChangeResponse {
//                 validated: true,
//                 reason: "".into(),
//             }))
//         } else {
//             Err(Status::unimplemented("Consensus node active")) // TODO: Transmit request to admin or start voiting for changes
//         }
//     }
// }

// #[ockam::node]
// async fn start(ctx: Context, iam_admin: bool, my_name: &str) -> ockam::Result<()> {
//     let relay_addr = std::env::var("OCKAM_RELAY_ADDRESS").unwrap();
//     let relay_port = std::env::var("OCKAM_RELAY_PORT").unwrap();
//     let relay = core::concat!(relay_addr, relay_port);

//     let identity = ockam::identity(&ctx).await?;
//     let state = Arc::new(RwLock::new(NodeState {
//         name: name.to_string(),
//         is_admin,
//         peers: HashMap::new(),
//     }));

//     // ------ Setting up requests ------
//     let grpc_addr = "127.0.0.1:50051";
//     let service = Node {
//         state: state.clone(),
//     };

//     tokio::spawn(async move {
//         Server::builder()
//             .add_service(NetworkNodeServer::new(service))
//             .serve(grpc_addr.parse().unwrap())
//             .await
//             .unwrap();
//     });

//     identity
//         .create_tcp_outlet("grpc-outlet", grpc_addr, TcpOutgoingOptions::new())
//         .await?;
//     identity
//         .create_secure_channel_listener("api", SecureChannelListenerOptions::new())
//         .await?;

//     let connection = ctx
//         .connect_tcp(relay, TcpConTcpIncomingOptions::new())
//         .await?;
//     if iam_admin {
//         identity
//             .create_forwarder(connection.clone(), "admin_1", RemoteForwarderOptions::new())
//             .await?;
//         println!("Started as admin. Waiting for on admin_1...");
//     }
// }

// async fn join_to(identity: ockam::identity::Identity, connetion: Connection) -> ockam::Result<()> {
//     let admin_route = route![connection, "forwarder-main_admin", "api"];

//     if let Ok(channel) = identity
//         .create_secure_channel(admin_route, SecureChannelOptions::new())
//         .await
//     {
//         identity
//             .create_tcp_inlet("127.0.0.1:6000", channel, TcpIncomingOptions::new())
//             .await?;
//         println!("Channel to owner main admin openned at localhost:6000");
//     }

//     Ok(())
// }
