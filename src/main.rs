use std::env;
use std::process::{Command, Child};

use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use actix_web::rt::System;
use serde_json::json;

async fn api(n: web::Path<u32>) -> impl Responder {
    HttpResponse::Ok().json(json!({ "n": n.into_inner() }))
}

async fn run_server(port: u16) {
    HttpServer::new(|| {
        App::new()
            .route("/api/{n}", web::get().to(api))
    })
    .bind(("127.0.0.1", port))
    .expect(&format!("Failed to bind to port {}", port))
    .run()
    .await
    .expect("Server error");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if let Some(pos) = args.iter().position(|x| x == "--port") {
        let port = args[pos + 1]
            .parse::<u16>()
            .expect("Invalid port number");
        System::new().block_on(run_server(port));
    } else {
        let cpu_count = num_cpus::get();
        let base_port: u16 = 8000;
        let mut children: Vec<Child> = Vec::new();

        for i in 0..cpu_count {
            let port = base_port + i as u16;
            let child = Command::new(env::current_exe().expect("Failed to get current exe"))
                .args(&["--port", &port.to_string()])
                .spawn()
                .expect("Failed to spawn worker process");
            children.push(child);
        }

        for mut child in children {
            child.wait().expect("Worker process failed");
        }
    }
}