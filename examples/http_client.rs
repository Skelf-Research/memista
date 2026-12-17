//! HTTP client example for Memista
//!
//! This example demonstrates how to interact with a running Memista server
//! using Rust's HTTP client. It shows how to:
//! - Insert chunks via the HTTP API
//! - Search for similar chunks
//! - Drop databases

use serde_json::{json, Value};
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    println!("Demonstrating HTTP client usage with Memista...");
    
    // Create a reqwest client
    let client = reqwest::Client::new();
    
    // Memista server URL
    let base_url = "http://127.0.0.1:8083";
    
    // Database ID for our example
    let database_id = "http_client_example_db";
    
    // Check if the server is running
    println!("Checking if Memista server is running...");
    let health_check = client.get(format!("{}/openapi.json", base_url)).send().await;
    
    match health_check {
        Ok(response) if response.status().is_success() => {
            println!("✓ Memista server is running");
        }
        _ => {
            println!("✗ Memista server is not running at {}", base_url);
            println!("Please start the server with: cargo run");
            return Ok(());
        }
    }
    
    // Clean up any existing database
    println!("\nCleaning up existing database...");
    let drop_payload = json!({
        "database_id": database_id
    });
    
    let drop_response = client
        .delete(format!("{}/v1/drop", base_url))
        .header("Content-Type", "application/json")
        .json(&drop_payload)
        .send()
        .await?;
    
    if drop_response.status().is_success() {
        println!("✓ Database cleanup completed");
    } else {
        println!("⚠ Database cleanup failed (might not have existed): {}", drop_response.status());
    }
    
    // Insert some chunks
    println!("\nInserting chunks...");
    let chunks = vec![
        json!({
            "embedding": [0.1, 0.2],
            "text": "This is the first example chunk",
            "metadata": "{\"source\": \"http_example1\"}"
        }),
        json!({
            "embedding": [0.3, 0.4],
            "text": "This is the second example chunk",
            "metadata": "{\"source\": \"http_example2\"}"
        }),
        json!({
            "embedding": [0.5, 0.6],
            "text": "This is the third example chunk",
            "metadata": "{\"source\": \"http_example3\"}"
        })
    ];
    
    let insert_payload = json!({
        "database_id": database_id,
        "chunks": chunks
    });
    
    let insert_response = client
        .post(format!("{}/v1/insert", base_url))
        .header("Content-Type", "application/json")
        .json(&insert_payload)
        .send()
        .await?;
    
    match insert_response.status() {
        reqwest::StatusCode::OK => {
            let response_body: Value = insert_response.json().await?;
            println!("✓ Successfully inserted chunks: {:?}", response_body);
        }
        status => {
            println!("✗ Failed to insert chunks: {}", status);
            return Ok(());
        }
    }
    
    // Search for similar chunks
    println!("\nSearching for similar chunks...");
    let search_payload = json!({
        "database_id": database_id,
        "embeddings": [[0.1, 0.2]],
        "num_results": 5
    });
    
    let search_response = client
        .post(format!("{}/v1/search", base_url))
        .header("Content-Type", "application/json")
        .json(&search_payload)
        .send()
        .await?;
    
    match search_response.status() {
        reqwest::StatusCode::OK => {
            let response_body: Value = search_response.json().await?;
            println!("✓ Search completed successfully");
            println!("Results: {:#}", response_body);
        }
        status => {
            println!("✗ Failed to search chunks: {}", status);
            return Ok(());
        }
    }
    
    // Drop the database
    println!("\nDropping database...");
    let drop_payload = json!({
        "database_id": database_id
    });
    
    let drop_response = client
        .delete(format!("{}/v1/drop", base_url))
        .header("Content-Type", "application/json")
        .json(&drop_payload)
        .send()
        .await?;
    
    match drop_response.status() {
        reqwest::StatusCode::OK => {
            let response_body: Value = drop_response.json().await?;
            println!("✓ Database dropped successfully: {:?}", response_body);
        }
        status => {
            println!("✗ Failed to drop database: {}", status);
        }
    }
    
    println!("\nHTTP client example completed successfully!");
    Ok(())
}
