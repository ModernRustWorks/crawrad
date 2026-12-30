use portadb::{ConnectOptions, Engine};

/// There was a provider that said it had connected and kept the rows in the memory of the
/// program, so they were lost when it closed. An address nobody answers for is an error.
#[tokio::test]
async fn an_address_of_redis_is_refused() {
    let options = ConnectOptions::new("redis://127.0.0.1:6379/0");
    let refused = Engine::connect(&options).await;
    let said = refused
        .map(|_| ())
        .expect_err("no provider for it")
        .to_string();
    assert!(said.contains("redis"), "{said}");
}
