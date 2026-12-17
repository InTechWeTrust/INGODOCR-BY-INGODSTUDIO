// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Photos from a phone (iPhone or Android, any browser): the window shows a QR code; the phone opens a small
//! page on this computer over the same Wi-Fi, takes pictures one after another and sends them as one document.
//! The server runs inside the app (no other process), only while the person has it on, behind a random key in
//! the address; it stops with "Stop" or when the app closes.

use crate::core::{Core, Request};
use anyhow::{Context, Result};
use serde::Serialize;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::io::Read;
use std::net::{IpAddr, UdpSocket};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const MAX_UPLOAD: u64 = 60 * 1024 * 1024;

#[derive(Clone, Serialize)]
pub struct Pairing {
    pub url: String,
    pub qr_svg: String,
}

struct Running {
    server: Arc<tiny_http::Server>,
    pairing: Pairing,
}

static RUNNING: Mutex<Option<Running>> = Mutex::new(None);

fn key() -> String {
    let a = RandomState::new().hash_one(std::time::SystemTime::now());
    let b = RandomState::new().hash_one(std::process::id());
    format!("{a:016x}{b:016x}")
}

/// The address other devices on the network reach this computer at (no packet is sent).
fn lan_ip() -> Result<IpAddr> {
    let s = UdpSocket::bind("0.0.0.0:0")?;
    s.connect("192.168.1.1:9").or_else(|_| s.connect("10.0.0.1:9"))?;
    let ip = s.local_addr()?.ip();
    anyhow::ensure!(!ip.is_loopback() && !ip.is_unspecified(), "this computer is not on a network");
    Ok(ip)
}

pub fn status() -> Option<Pairing> {
    RUNNING.lock().ok()?.as_ref().map(|r| r.pairing.clone())
}

pub fn start(core: Arc<Core>) -> Result<Pairing> {
    let mut running = RUNNING.lock().map_err(|_| anyhow::anyhow!("phone server busy"))?;
    if let Some(r) = running.as_ref() {
        return Ok(r.pairing.clone());
    }
    let ip = lan_ip()?;
    let server =
        Arc::new(tiny_http::Server::http((ip, 0)).map_err(|e| anyhow::anyhow!("cannot open the phone server: {e}"))?);
    let port = server.server_addr().to_ip().map(|a| a.port()).context("no port")?;
    let token = key();
    let url = format!("http://{ip}:{port}/{token}");
    let qr = qrcode::QrCode::new(url.as_bytes())?;
    let qr_svg = qr.render::<qrcode::render::svg::Color>().min_dimensions(240, 240).quiet_zone(true).build();
    let pairing = Pairing { url, qr_svg };
    let worker = Arc::clone(&server);
    std::thread::Builder::new().name("phone".into()).spawn(move || serve(worker, core, token))?;
    *running = Some(Running { server, pairing: pairing.clone() });
    Ok(pairing)
}

pub fn stop() {
    if let Ok(mut r) = RUNNING.lock()
        && let Some(r) = r.take()
    {
        r.server.unblock();
    }
}

fn serve(server: Arc<tiny_http::Server>, core: Arc<Core>, token: String) {
    let base = format!("/{token}");
    let mut batch: Vec<PathBuf> = Vec::new();
    for mut req in server.incoming_requests() {
        let url = req.url().to_string();
        let (path, query) = url.split_once('?').unwrap_or((url.as_str(), ""));
        let reply = match (req.method(), path.strip_prefix(&base)) {
            (tiny_http::Method::Get, Some("" | "/")) => html(PAGE),
            (tiny_http::Method::Post, Some("/up")) => {
                let name = query.split('&').find_map(|kv| kv.strip_prefix("name=")).unwrap_or("photo");
                let mut body = Vec::new();
                let r =
                    req.as_reader().take(MAX_UPLOAD + 1).read_to_end(&mut body).map_err(anyhow::Error::from).and_then(
                        |_| {
                            anyhow::ensure!(body.len() as u64 <= MAX_UPLOAD, "over 60 MB");
                            crate::folders::to_inbox(&core, name, &body)
                        },
                    );
                match r {
                    Ok(file) => {
                        batch.push(file);
                        core.emit("phone", serde_json::json!({ "received": batch.len() }));
                        text(200, &batch.len().to_string())
                    }
                    Err(e) => text(400, &format!("{e:#}")),
                }
            }
            (tiny_http::Method::Post, Some("/read")) => {
                let merge = !query.contains("merge=0");
                let files = std::mem::take(&mut batch);
                if files.is_empty() {
                    text(400, "no pictures")
                } else {
                    let r = Request { files, origin: "phone".into(), merge, remove: true, ..Default::default() };
                    match core.enqueue(r) {
                        Ok(_) => text(200, "ok"),
                        Err(e) => text(500, &format!("{e:#}")),
                    }
                }
            }
            _ => text(404, "not found"),
        };
        let _ = req.respond(reply);
    }
}

type Reply = tiny_http::Response<std::io::Cursor<Vec<u8>>>;

fn header(v: &str) -> tiny_http::Header {
    tiny_http::Header::from_bytes(&b"Content-Type"[..], v.as_bytes()).expect("static header")
}

fn html(body: &str) -> Reply {
    tiny_http::Response::from_data(body.as_bytes().to_vec()).with_header(header("text/html; charset=utf-8"))
}

fn text(code: u16, body: &str) -> Reply {
    tiny_http::Response::from_data(body.as_bytes().to_vec())
        .with_status_code(code)
        .with_header(header("text/plain; charset=utf-8"))
}

const PAGE: &str = r#"<!doctype html><html lang="th"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>INGODOCR</title><style>
body{font:17px/1.5 system-ui,sans-serif;margin:0;padding:22px;background:#f4f7fc;color:#0f1b2d}
h1{font-size:22px;margin:0 0 4px}p{margin:0 0 16px;color:#5b6980}
label.big,button{display:block;width:100%;box-sizing:border-box;text-align:center;padding:18px;border-radius:14px;font-size:19px;font-weight:700;margin:12px 0;border:0}
label.big{background:#2563eb;color:#fff}button{background:#12875a;color:#fff}button:disabled{opacity:.45}
input[type=file]{display:none}#n{font-size:40px;font-weight:800;text-align:center}#msg{text-align:center;min-height:1.5em}
</style></head><body>
<h1>INGODOCR</h1><p>ถ่ายทีละหน้า แล้วกดส่ง · Take one page at a time, then send.</p>
<label class="big">📷 ถ่ายหน้า / Take a page<input id="cam" type="file" accept="image/*" capture="environment"></label>
<label class="big" style="background:#0f1b2d">🖼 เลือกรูปหรือ PDF / Choose files<input id="pick" type="file" accept="image/*,application/pdf" multiple></label>
<div id="n">0</div><div id="msg">หน้า · pages</div>
<label><input id="one" type="checkbox" checked> รวมเป็นเอกสารเดียว · one document</label>
<button id="send" disabled>✓ ส่งให้อ่าน · Read them</button>
<script>
const n=document.getElementById('n'),msg=document.getElementById('msg'),send=document.getElementById('send');let count=0,busy=0;
async function up(files){for(const f of files){busy++;msg.textContent='กำลังส่ง… sending';
 try{const r=await fetch(location.pathname.replace(/\/$/,'')+'/up?name='+encodeURIComponent(f.name),{method:'POST',body:f});
 if(!r.ok)throw new Error(await r.text());count=+(await r.text());n.textContent=count;msg.textContent='หน้า · pages';}
 catch(e){msg.textContent='ส่งไม่ได้ · failed: '+e.message}busy--;}send.disabled=!count||busy>0;}
for(const id of ['cam','pick'])document.getElementById(id).onchange=e=>{up([...e.target.files]);e.target.value='';};
send.onclick=async()=>{send.disabled=true;const m=document.getElementById('one').checked?1:0;
 const r=await fetch(location.pathname.replace(/\/$/,'')+'/read?merge='+m,{method:'POST'});
 msg.textContent=r.ok?'ส่งแล้ว ดูผลบนคอม · Sent. See the computer.':'ผิดพลาด · error: '+await r.text();if(r.ok){count=0;n.textContent=0;}};
</script></body></html>"#;

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};

    fn post(url: &str, path: &str, body: &[u8]) -> String {
        let rest = url.strip_prefix("http://").unwrap();
        let (host, token) = rest.split_once('/').unwrap();
        let mut s = std::net::TcpStream::connect(host).unwrap();
        write!(
            s,
            "POST /{token}{path} HTTP/1.1\r\nHost: {host}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )
        .unwrap();
        s.write_all(body).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    }

    /// The phone path end to end: QR address, two uploads, one merged document read and kept.
    #[test]
    fn phone_upload_reads_one_document() {
        let data = std::env::temp_dir().join(format!("ingodocr-phone-{}", std::process::id()));
        // SAFETY: set before any thread of this test reads it.
        unsafe { std::env::set_var("INGODOCR_DATA", &data) };
        if ingod_engine::find_openthai().is_none() {
            eprintln!("no OpenThai pack: set INGODOCR_OPENTHAI");
            return;
        }
        let core = crate::core::Core::open().unwrap();
        let mut s = core.settings();
        s.auto_export = false;
        core.save_settings(s).unwrap();
        let p = super::start(std::sync::Arc::clone(&core)).unwrap();
        assert!(p.qr_svg.contains("<svg"));
        let png = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/fixtures/single_line.png")).unwrap();
        assert!(post(&p.url, "/up?name=a.png", &png).ends_with("1"));
        assert!(post(&p.url, "/up?name=b.png", &png).ends_with("2"));
        assert!(post(&p.url, "/up?name=x.txt", b"hello").starts_with("HTTP/1.1 400"));
        assert!(post(&p.url, "/read?merge=1", b"").starts_with("HTTP/1.1 200"));
        let bad = p.url.replace(&p.url[p.url.len() - 8..], "00000000");
        assert!(post(&bad, "/read", b"").starts_with("HTTP/1.1 404"));
        let job = core.jobs().last().unwrap().id;
        let view = core.wait(job, std::time::Duration::from_secs(60)).unwrap();
        assert_eq!(view.state, "done", "{:?}", view.error);
        let docs = core.store.list();
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].pages, 2);
        assert_eq!(std::fs::read_dir(core.store.inbox()).unwrap().count(), 0, "inbox copies are removed");
        super::stop();
        assert!(super::status().is_none());
        let _ = std::fs::remove_dir_all(data);
    }
}
