use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS},
    window::WindowId,
};
struct MacApp {
    start: Option<(std::os::unix::net::UnixListener, bool)>,
    running: Option<(State, Ids)>,
}
impl ApplicationHandler for MacApp {
    fn resumed(&mut self, _: &ActiveEventLoop) {
        if let Some((listener, capture)) = self.start.take() {
            let _ = mac_notification_sys::set_application("local.snapper");
            let mut s = setup(listener, capture);
            if !capture && !std::env::args().any(|a| a == "--minimized") {
                open_settings(&mut s);
            }
            let ids = Ids::of(&s.items);
            self.running = Some((s, ids));
        }
    }
    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if let Some((s, ids)) = &mut self.running {
            if let Some(img) = crate::macos::pending_save() {
                save_image(s, &img);
            }
            if !poll(s, ids) {
                el.exit();
                return;
            }
        }
        el.set_control_flow(ControlFlow::WaitUntil(
            Instant::now() + Duration::from_millis(40),
        ));
    }
}
fn mac_run(listener: std::os::unix::net::UnixListener, capture: bool) -> i32 {
    let mut builder = EventLoop::builder();
    builder
        .with_activation_policy(ActivationPolicy::Accessory)
        .with_activate_ignoring_other_apps(false);
    let Ok(el) = builder.build() else { return 1 };
    let mut app = MacApp {
        start: Some((listener, capture)),
        running: None,
    };
    let result = el.run_app(&mut app);
    let _ = std::fs::remove_file(sys::socket_path());
    i32::from(result.is_err())
}
fn notify(title: &str, body: &str, reveal: Option<PathBuf>) {
    let (title, body) = (title.to_owned(), body.to_owned());
    std::thread::spawn(move || {
        use mac_notification_sys::{Notification, NotificationResponse};
        let response = Notification::new()
            .title(&title)
            .message(&body)
            .wait_for_click(reveal.is_some())
            .send();
        if let (Ok(NotificationResponse::Click), Some(file)) = (response, reveal) {
            sys::reveal_file(&file);
        }
    });
}

fn lines_label(lang: Lang, n: usize) -> String {
    let t = strings::tr(lang);
    let idx = match lang.code() {
        "ru" | "uk" => {
            let (m10, m100) = (n % 10, n % 100);
            if m10 == 1 && m100 != 11 {
                0
            } else if (2..=4).contains(&m10) && !(12..=14).contains(&m100) {
                1
            } else {
                2
            }
        }
        _ => usize::from(n != 1),
    };
    t.text_lines[idx].replace("{n}", &n.to_string())
}
