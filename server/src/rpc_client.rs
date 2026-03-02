pub async fn send_join_request(
    local_inlet_addr: &str,
    name: &str,
    identity: Identity,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut client = NetworkNodeClient::connect(format!("http://{}", local_inlet_addr)).await?;

    let request = tonic::Request::new(JoinRequest {
        name: name.into(),
        public_key: identity.identifier().into(),
    });

    let response = client.join(request).await?;
    println!("Network answer: {:?}", response.into_inner());
    Ok(())
}
