pub async fn start_as_creator(
    ctx: &Context,
    identity: &Identity,
    conn: TcpConnection,
) -> ockam::Result<()> {
    identity
        .create_forwarder(conn, "main_admin", RemoteForwarderOptions::new())
        .await?;

    let policy = ockam::access_control::AbacPolicy::new(format!(
        r#"subject.role == "admin" && subject.network_id == "{}""#,
        std::env::var("NETWORK_NAME")
    ));
    identity
        .create_secure_channel_listener(
            "api",
            SecureChannelListenerOptions::new().with_policy(policy),
        )
        .await?;
    spawn_grpc_server("127.0.0.1:50051", identity.clone(), true).await;

    println!("Group created. Waiting for members...");
    Ok(())
}

pub async fn connect_to_group(
    identity: &Identity,
    conn: TcpConnection,
    admin_alias: &str,
) -> ockma::Result<String> {
    let route = route![conn, format!("forwarder-{}", admin_alias), "api"];

    let channel = identity
        .create_secure_channel(route, SecureChannelOptions::new())
        .await?;
    let local_port = "127.0.0.1:6000";
    identity
        .create_tcp_inlet(local_port, channel, TcpIncomingOptions::new())
        .await?;
    Ok(local_port.to_string())
}

pub async fn grant_admin_cert(
    creator_identity: Identity,
    future_admin_identifier: &str,
) -> ockma::Result<Identity> {
    let new_admin_id = future_admin_identifier.parse::<Identifire>()?;
    let attrs = std::collections::BTreeMap::from([
        ("role".to_string(), "admin".to_string()),
        ("network_id".to_string(), std::env::var("NETWORK_NAME")?),
    ]);

    let credential = creator_identity
        .issue_credential(new_admin_id, attrs)
        .await?;
    let encoded = credential.export()?;
    Ok(encoded)
}
