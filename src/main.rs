use messhy::{
    Result,
    client::WebTransportClient,
    messages::{Request, Response},
    server::WebTransportServer,
    services::rendezvous::{RendezvousRequest, RendezvousResponse},
};
use std::{env, time::Duration};

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage:");
        println!("  {} server [port]", args[0]);
        println!("  {} client [server_addr:port] [name]", args[0]);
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
            let name = args.get(3).map_or("Alice", String::as_str);

            let client = WebTransportClient::new()?;
            let connection = client.connect(server_addr).await?;

            // Send a rendezvous register request
            let request = Request::Rendezvous(RendezvousRequest::Register {
                name: name.to_string(),
            });
            let response = WebTransportClient::send_request(&connection, &request).await?;

            match response {
                Response::Rendezvous(RendezvousResponse::Registered { id }) => {
                    println!("Successfully registered '{name}' with ID: {id}");
                }
                Response::Error { message } => {
                    eprintln!("Registration failed: {message}");
                }
                _ => {
                    eprintln!("Unexpected response type");
                }
            }

            WebTransportClient::send_datagram(&connection, b"Datagram test")?;

            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        _ => {
            println!("Unknown command. Use 'server' or 'client'");
        }
    }

    Ok(())
}
