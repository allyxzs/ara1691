
use std::io::{Read,Write};
use std::net::TcpListener;
fn main(){
 let args:Vec<String>=std::env::args().collect();
 match args.get(1).map(|s|s.as_str()){
  Some("--version")|Some("version")=>println!("ara1691 1.0.0"),
  Some("demo")=>println!("{}",ara1691::analyze(ara1691::DEMO).unwrap().json),
  Some("analyze")=>{let data=std::fs::read_to_string(&args[2]).unwrap();
    match ara1691::analyze(&data){Ok(r)=>println!("{}",r.json),Err(e)=>{eprintln!("{}",e);std::process::exit(1)}}}
  Some("grafico")=>{let svg=ara1691::grafico_svg();
    if let Some(p)=args.get(2){std::fs::write(p,svg).unwrap();}else{print!("{}",svg);}}
  Some("serve")=>serve(),
  _=>println!("usage: ara1691 demo|analyze <file.json>|grafico [path]|serve|--version"),
 }
}
fn serve(){
 let listener=TcpListener::bind("127.0.0.1:16910").unwrap();
 println!("ara1691 http://127.0.0.1:16910");
 for stream in listener.incoming(){if let Ok(mut s)=stream{
  let mut buf=[0u8;65536];let read=s.read(&mut buf).unwrap_or(0);
  let req=String::from_utf8_lossy(&buf[..read]).to_string();
  let (code,ctype,body)=if req.starts_with("GET / ")||req.starts_with("GET / HTTP"){(200,"text/html; charset=utf-8",ara1691::page_html().to_string())}
   else if req.contains("/api/health"){(200,"application/json",r#"{"ok":true,"agente":"ara1691","porta":16910}"#.to_string())}
   else if req.contains("/api/demo"){(200,"application/json",format!(r#"{{"input":{},"result":{}}}"#,ara1691::DEMO,ara1691::analyze(ara1691::DEMO).unwrap().json))}
   else if req.starts_with("POST /api/analyze"){let body=req.split("\r\n\r\n").nth(1).unwrap_or("");
     match ara1691::analyze(body){Ok(r)=>(200,"application/json",r.json),Err(e)=>(400,"application/json",format!(r#"{{"error":"{}"}}"#,e))}}
   else{(404,"application/json",r#"{"error":"not found"}"#.to_string())};
  let resp=format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",code,ctype,body.len(),body);
  let _=s.write_all(resp.as_bytes());
 }}
}
