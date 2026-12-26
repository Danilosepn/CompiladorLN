use compilador_ln::machine::{run_machine, MachineRequest};
use std::env;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn main() {
    let port = env::var("PORT").ok().and_then(|p|p.parse().ok()).unwrap_or(8080);
    let address = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&address).unwrap_or_else(|e|panic!("No se pudo iniciar el servidor en {address}: {e}"));
    println!("CompiladorLN disponible en http://localhost:{port}");
    for stream in listener.incoming().flatten() { handle(stream); }
}

fn handle(mut stream: TcpStream) {
    let mut buffer=[0u8;65536];
    let size=match stream.read(&mut buffer){Ok(n)=>n,Err(_)=>return};
    let request=String::from_utf8_lossy(&buffer[..size]);
    let mut lines=request.lines();
    let head=lines.next().unwrap_or("");
    let mut parts=head.split_whitespace();
    let method=parts.next().unwrap_or("");
    let path=parts.next().unwrap_or("/");
    let path_only=path.split('?').next().unwrap_or("/");

    let body=request.split("\r\n\r\n").nth(1).unwrap_or("").trim_end_matches('\0').to_string();
    let (status,ctype,bytes)=match (method,path_only) {
        ("GET","/"|"/index.html") => ("200 OK","text/html; charset=utf-8",include_bytes!("../web/index.html").to_vec()),
        ("GET","/styles.css") => ("200 OK","text/css; charset=utf-8",include_bytes!("../web/styles.css").to_vec()),
        ("GET","/app.js") => ("200 OK","application/javascript; charset=utf-8",include_bytes!("../web/app.js").to_vec()),
        ("GET","/api/health") => ("200 OK","application/json",br#"{"status":"ok","compiler":"rust"}"#.to_vec()),
        ("GET","/api/phases") => ("200 OK","application/json",r#"{"phases":[{"number":1,"name":"Análisis léxico"},{"number":2,"name":"Análisis sintáctico"},{"number":3,"name":"Análisis semántico"},{"number":4,"name":"Generación intermedia"},{"number":5,"name":"Optimización"},{"number":6,"name":"Generación de código"},{"number":7,"name":"Ensamblado"},{"number":8,"name":"Ejecutar en RAM"}]}"#.as_bytes().to_vec()),
        ("POST","/api/machine"|"/api/execute"|"/api/ejecutar"|"/api/run") => {
            match serde_json::from_str::<MachineRequest>(&body) {
                Ok(request)=>{
                    let response=run_machine(&request);
                    ("200 OK","application/json",serde_json::to_vec(&response).unwrap_or_else(|_|b"{}".to_vec()))
                }
                Err(e)=>("400 Bad Request","application/json",format!(r#"{{"success":false,"diagnostics":[{{"phase":1,"severity":"error","message":"JSON inválido: {}","locality":0}}]}}"#,e).into_bytes())
            }
        }
        ("POST","/api/compile"|"/api/compilar"|"/compile") => {
            match serde_json::from_str::<serde_json::Value>(&body) {
                Ok(v)=>{
                    let source=v.get("source").and_then(|s|s.as_str()).unwrap_or("");
                    if source.lines().next().is_some_and(|line| line.trim().split_whitespace().next().and_then(|v|v.parse::<usize>().ok()).is_some()) {
                        let request=MachineRequest {source:Some(source.into()),data:Vec::new(),instructions:Vec::new(),inputs:v.get("inputs").and_then(|i|i.as_array()).map(|a|a.iter().filter_map(|n|n.as_i64()).collect()).unwrap_or_default(),optimize:v.get("optimize").and_then(|b|b.as_bool()).unwrap_or(false)};
                        let response=run_machine(&request);
                        ("200 OK","application/json",serde_json::to_vec(&response).unwrap_or_else(|_|b"{}".to_vec()))
                    } else {
                        let body=format!(r#"{{"success":false,"diagnostics":[{{"phase":1,"severity":"error","message":"Se requiere el formato de máquina: datos 000-099, delimitador 100 e instrucciones desde 101","locality":null}}]}}"#);
                        ("400 Bad Request","application/json",body.into_bytes())
                    }
                }
                Err(e)=>{
                    let body=format!(r#"{{"success":false,"errors":[{{"phase":"api","severity":"error","message":"JSON inválido: {}","line":1,"column":1}}],"phases":[]}}"#,e);
                    ("400 Bad Request","application/json",body.into_bytes())
                }
            }
        }
        _ => ("404 Not Found","application/json",br#"{"error":"Ruta no encontrada"}"#.to_vec()),
    };
    let response=format!("HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",bytes.len());
    let _=stream.write_all(response.as_bytes());
    let _=stream.write_all(&bytes);
}
