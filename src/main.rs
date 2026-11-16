#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use serde::Deserialize;
use std::sync::{Arc, Mutex};
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{ElementState, Event, KeyEvent, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    keyboard::KeyCode,
    window::{Fullscreen, Icon, WindowBuilder},
};
use wry::{NewWindowResponse, PermissionResponse, Rect, WebViewBuilder};

#[cfg(target_os = "linux")]
use webkit2gtk::{PolicyDecisionExt, ResponsePolicyDecisionExt, URIRequestExt, WebViewExt};
#[cfg(target_os = "linux")]
use {
    gtk::prelude::*,
    tao::platform::unix::WindowExtUnix,
    webkit2gtk::{PolicyDecisionType, ResponsePolicyDecision},
    wry::{WebViewBuilderExtUnix, WebViewExtUnix},
};

#[derive(Debug, Deserialize)]
struct Command {
    cmd: String,
    value: Option<String>,
}

fn valid_url(text: &str) -> Option<url::Url> {
    let u = url::Url::parse(text.trim()).ok()?;
    if !matches!(u.scheme(), "http" | "https")
        || u.host_str().is_none()
        || !u.username().is_empty()
        || u.password().is_some()
    {
        return None;
    }
    Some(u)
}

fn bounds(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect {
        position: LogicalPosition::new(x, y).into(),
        size: LogicalSize::new(w.max(1.0), h.max(1.0)).into(),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Some Linux GPU/driver combinations fail to render WebKit's DMA-BUF
    // surfaces, leaving the entire window blank. Respect an explicit override.
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    let event_loop = EventLoopBuilder::<Command>::with_user_event().build();
    let rgba = image::load_from_memory(include_bytes!("../assets/quiet-player.png"))?.into_rgba8();
    let (width, height) = rgba.dimensions();
    let icon = Icon::from_rgba(rgba.into_raw(), width, height).ok();
    let window = WindowBuilder::new()
        .with_title("Quiet Player")
        .with_inner_size(LogicalSize::new(1000.0, 700.0))
        .with_window_icon(icon)
        .build(&event_loop)?;
    let proxy = event_loop.create_proxy();
    let site_proxy = proxy.clone();
    let allowed_host = Arc::new(Mutex::new(None::<String>));
    let chrome_builder = WebViewBuilder::new()
        .with_html(include_str!("toolbar.html"))
        .with_bounds(bounds(0.0, 0.0, 1000.0, 80.0))
        .with_ipc_handler(move |request| {
            if let Ok(cmd) = serde_json::from_str::<Command>(request.body()) {
                let _ = proxy.send_event(cmd);
            }
        });
    let site_builder = WebViewBuilder::new().with_html("<html style='background:#000'></html>")
        .with_bounds(bounds(0.0,80.0,1000.0,620.0))
        .with_initialization_script_for_main_only(include_str!("../vendor/darkreader/darkreader.js"), false)
        .with_initialization_script_for_main_only("DarkReader.enable({darkSchemeBackgroundColor:'#14130f',darkSchemeTextColor:'#f0e7d5',brightness:100,contrast:90,sepia:8});", false)
        .with_initialization_script("window.addEventListener('keydown',e=>{if(e.key==='Escape')window.ipc.postMessage('exit_fullscreen');if(e.key==='F11'){e.preventDefault();window.ipc.postMessage('fullscreen')}})")
        .with_ipc_handler(move |request| {
            // Untrusted sites may only request these harmless display actions.
            if matches!(request.body().as_str(), "exit_fullscreen" | "fullscreen") {
                let _ = site_proxy.send_event(Command { cmd: request.body().to_owned(), value: None });
            }
        })
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_permission_handler(|_| PermissionResponse::Deny);
    // WebView2's NavigationStarting is for the top-level view. Wry's GTK
    // NavigationAction handler includes iframes, so Linux uses response policy
    // below instead to avoid blocking verification and embedded players.
    #[cfg(not(target_os = "linux"))]
    let site_builder = {
        let navigation_host = allowed_host.clone();
        site_builder.with_navigation_handler(move |text| {
            if text == "about:blank" {
                return true;
            }
            let Some(u) = valid_url(&text) else {
                return false;
            };
            let host = u.host_str().unwrap_or("");
            match &*navigation_host.lock().unwrap() {
                Some(allowed) => host == allowed || host.ends_with(&format!(".{allowed}")),
                None => false,
            }
        })
    };
    #[cfg(target_os = "linux")]
    let (chrome, site) = {
        let fixed = gtk::Fixed::new();
        window
            .default_vbox()
            .unwrap()
            .pack_start(&fixed, true, true, 0);
        let chrome = chrome_builder.build_gtk(&fixed)?;
        let site = site_builder.build_gtk(&fixed)?;
        fixed.show_all();
        (chrome, site)
    };
    #[cfg(not(target_os = "linux"))]
    let (chrome, site) = (
        chrome_builder.build_as_child(&window)?,
        site_builder.build_as_child(&window)?,
    );
    #[cfg(target_os = "linux")]
    {
        let navigation_host = allowed_host.clone();
        site.webview()
            .connect_decide_policy(move |_web, decision, kind| {
                if kind != PolicyDecisionType::Response {
                    return false;
                }
                let Some(response) = decision.dynamic_cast_ref::<ResponsePolicyDecision>() else {
                    return false;
                };
                if !response.is_main_frame_main_resource() {
                    return false;
                }
                let Some(request) = response.request() else {
                    return false;
                };
                let Some(uri) = request.uri() else {
                    return false;
                };
                let Some(u) = valid_url(&uri) else {
                    return false;
                };
                let host = u.host_str().unwrap_or("");
                if let Some(allowed) = &*navigation_host.lock().unwrap() {
                    if host != allowed && !host.ends_with(&format!(".{allowed}")) {
                        decision.ignore();
                        return true;
                    }
                }
                false
            });
    }

    if let Some(initial) = std::env::args().nth(1).as_deref().and_then(valid_url) {
        *allowed_host.lock().unwrap() = initial.host_str().map(str::to_owned);
        site.load_url(initial.as_str())?;
        let _ = chrome.evaluate_script(&format!(
            "document.querySelector('#url').value={}",
            serde_json::to_string(initial.as_str())?
        ));
    }

    let mut fullscreen = false;
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        let mut resize = false;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *control_flow = ControlFlow::Exit,
            Event::WindowEvent { event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }, .. } => resize = true,
            Event::WindowEvent { event: WindowEvent::KeyboardInput { event: KeyEvent { physical_key: key, state: ElementState::Pressed, .. }, .. }, .. } if key == KeyCode::F11 || (key == KeyCode::Escape && fullscreen) => {
                fullscreen = !fullscreen;
                window.set_fullscreen(if fullscreen { Some(Fullscreen::Borderless(None)) } else { None });
                resize = true;
            },
            Event::UserEvent(command) => {
                let mut message = None;
                match command.cmd.as_str() {
                    "open" => if let Some(u) = command.value.as_deref().and_then(valid_url) {
                        *allowed_host.lock().unwrap() = u.host_str().map(str::to_owned);
                        if site.load_url(u.as_str()).is_err() { message = Some("Could not open the site."); }
                        else { message = Some("Complete any human verification in the site view."); }
                    } else { message = Some("Enter a full HTTP or HTTPS URL."); },
                    "isolate" => { let _ = site.evaluate_script(include_str!("isolate.js")); message = Some("Player-only view requested. Show page restores the site."); },
                    "restore" => { let _ = site.evaluate_script("document.getElementById('__quiet_style')?.remove();document.querySelectorAll('[data-quiet-player]').forEach(e=>e.removeAttribute('data-quiet-player'));document.querySelectorAll('[data-quiet-had-controls]').forEach(e=>{e.controls=e.getAttribute('data-quiet-had-controls')==='yes';e.removeAttribute('data-quiet-had-controls')});"); },
                    "back" => { let _ = site.evaluate_script("history.back()"); },
                    "stop" => { let _ = site.load_url("about:blank"); message = Some("Stopped."); },
                    "fullscreen" => { fullscreen = !fullscreen; window.set_fullscreen(if fullscreen { Some(Fullscreen::Borderless(None)) } else { None }); resize = true; },
                    "exit_fullscreen" if fullscreen => { fullscreen = false; window.set_fullscreen(None); resize = true; },
                    _ => (),
                }
                if let Some(message) = message { let _ = chrome.evaluate_script(&format!("window.setStatus({})", serde_json::to_string(message).unwrap())); }
            },
            _ => (),
        }
        if resize {
            let size = window.inner_size().to_logical::<f64>(window.scale_factor());
            let h = if fullscreen { 0.0 } else { 80.0 };
            let _ = chrome.set_visible(!fullscreen);
            let _ = chrome.set_bounds(bounds(0.0,0.0,size.width,h));
            let _ = site.set_bounds(bounds(0.0,h,size.width,size.height-h));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::valid_url;
    #[test]
    fn accepts_only_web_urls_without_credentials() {
        assert!(valid_url("https://example.com/watch").is_some());
        assert!(valid_url("file:///etc/passwd").is_none());
        assert!(valid_url("https://user:password@example.com/").is_none());
        assert!(valid_url("javascript:alert(1)").is_none());
    }
}
