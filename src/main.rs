use compilador_ln::machine::{run_machine, MachineRequest};
use std::env;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};

const MAX_REQUEST_BODY_BYTES: usize = 1_048_576;

fn main() {
    let port = env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let address = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&address)
        .unwrap_or_else(|e| panic!("No se pudo iniciar el servidor en {address}: {e}"));
    println!("CompiladorLN disponible en http://localhost:{port}");
    for stream in listener.incoming().flatten() {
        handle(stream);
    }
}

fn handle(mut stream: TcpStream) {
    let Ok(reader_stream) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(reader_stream);
    let mut head = String::new();
    if reader.read_line(&mut head).is_err() || head.is_empty() {
        return;
    }
    let mut content_length = 0usize;
    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) if line == "\r\n" || line == "\n" => break,
            Ok(_) => {
                if let Some((name, value)) = line.split_once(':') {
                    if name.eq_ignore_ascii_case("content-length") {
                        let Ok(length) = value.trim().parse::<usize>() else {
                            write_http_response(
                                &mut stream,
                                "400 Bad Request",
                                "application/json",
                                br#"{"error":"Content-Length invalido"}"#,
                            );
                            return;
                        };
                        content_length = length;
                    }
                }
            }
        }
    }
    if content_length > MAX_REQUEST_BODY_BYTES {
        write_http_response(
            &mut stream,
            "413 Payload Too Large",
            "application/json",
            br#"{"error":"La solicitud supera el limite de 1 MiB"}"#,
        );
        return;
    }
    let mut body_bytes = vec![0u8; content_length];
    if reader.read_exact(&mut body_bytes).is_err() {
        write_http_response(
            &mut stream,
            "400 Bad Request",
            "application/json",
            br#"{"error":"Cuerpo HTTP incompleto"}"#,
        );
        return;
    }
    let body = String::from_utf8_lossy(&body_bytes);
    let mut parts = head.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");
    let path_only = path.split('?').next().unwrap_or("/");

    let (status,ctype,bytes)=match (method,path_only) {
        ("GET","/"|"/index.html") => ("200 OK","text/html; charset=utf-8",include_bytes!("../web/index.html").to_vec()),
        ("GET","/styles.css") => ("200 OK","text/css; charset=utf-8",include_bytes!("../web/styles.css").to_vec()),
        ("GET","/app.js") => ("200 OK","application/javascript; charset=utf-8",include_bytes!("../web/app.js").to_vec()),
        ("GET","/api/health") => ("200 OK","application/json",br#"{"status":"ok","compiler":"rust"}"#.to_vec()),
        ("GET","/api/phases") => ("200 OK","application/json",r#"{"phases":[{"number":1,"name":"Preprocesamiento y DFA léxico"},{"number":2,"name":"Análisis sintáctico descendente"},{"number":3,"name":"Análisis semántico"},{"number":4,"name":"Generación de representación intermedia"},{"number":5,"name":"Optimización de flujo"},{"number":6,"name":"Generación de código objeto"},{"number":7,"name":"Ensamblado y verificación"},{"number":8,"name":"Ejecución paso a paso en RAM"}]}"#.as_bytes().to_vec()),
        ("POST","/api/machine"|"/api/execute"|"/api/ejecutar"|"/api/run") => {
            match serde_json::from_str::<MachineRequest>(&body) {
                Ok(request)=>{
                    let response=run_machine(&request);
                    ("200 OK","application/json",serde_json::to_vec(&response).unwrap_or_else(|_|b"{}".to_vec()))
                }
                Err(e)=>json_error("JSON inválido",&e.to_string())
            }
        }
        ("POST","/api/compile"|"/api/compilar"|"/compile") => {
            match serde_json::from_str::<MachineRequest>(&body) {
                Ok(request)=>{
                    if request.source.is_some() {
                        let response=run_machine(&request);
                        ("200 OK","application/json",serde_json::to_vec(&response).unwrap_or_else(|_|b"{}".to_vec()))
                    } else {
                        json_error("Falta el campo obligatorio 'source'","/api/compile procesa texto en formato de máquina")
                    }
                }
                Err(e)=>json_error("JSON inválido",&e.to_string())
            }
        }
        _ => ("404 Not Found","application/json",br#"{"error":"Ruta no encontrada"}"#.to_vec()),
    };
    write_http_response(&mut stream, status, ctype, &bytes);
}

fn json_error(prefix: &str, detail: &str) -> (&'static str, &'static str, Vec<u8>) {
    let body = serde_json::json!({
        "success":false,
        "diagnostics":[{
            "phase":1,
            "severity":"error",
            "message":format!("{prefix}: {detail}"),
            "locality":null
        }]
    });
    (
        "400 Bad Request",
        "application/json",
        serde_json::to_vec(&body).unwrap_or_else(|_| b"{\"success\":false}".to_vec()),
    )
}

fn write_http_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let response=format!("HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len());
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.write_all(body);
}
