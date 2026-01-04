use messhy::{Result, client::WebTransportClient, server::WebTransportServer};
use std::{env, time::Duration};

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage:");
        println!("  {} server [port]", args[0]);
        println!("  {} client [server_addr:port] [message]", args[0]);
        return Ok(());
    }

    match args[1].as_str() {
        "server" => {
            let port: u16 = args.get(2).and_then(|p| p.parse().ok()).unwrap_or(4433);
            let addr = format!("127.0.0.1:{port}").parse()?;
            let server = WebTransportServer::new(addr)?;
            server.run().await?;
        }
        "client" => {
            let server_addr = args
                .get(2)
                .unwrap_or(&"127.0.0.1:4433".to_string())
                .parse()?;
            let message: &str = args.get(3).map_or("Hello, WebTransport!", String::as_str);

            let client = WebTransportClient::new()?;
            let connection = client.connect(server_addr).await?;

            let response =
                WebTransportClient::send_message(&connection, message.as_bytes()).await?;
            println!("Server response: {}", String::from_utf8_lossy(&response));

            WebTransportClient::send_datagram(&connection, b"Datagram test")?;

            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        _ => {
            println!("Unknown command. Use 'server' or 'client'");
        }
    }

    Ok(())
}
