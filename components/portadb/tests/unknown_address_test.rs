use portadb::{ConnectOptions, Engine};

/// It was taken for the name of a file of SQLite, as every address that is not known.
#[tokio::test]
async fn an_address_of_no_database_here_is_refused() {
    for (url, scheme) in [
        ("redis://127.0.0.1:6379/0", "redis"),
        ("oracle://localhost/xe", "oracle"),
    ] {
        let refused = Engine::connect(&ConnectOptions::new(url)).await;
        let said = refused.map(|_| ()).expect_err(url).to_string();
        assert!(said.contains(&format!("`{scheme}`")), "{said}");
    }
}
