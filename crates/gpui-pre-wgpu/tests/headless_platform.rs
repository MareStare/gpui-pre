//! A headless platform runs an app in real time with no OS window.

#![cfg(not(target_family = "wasm"))]

use std::{cell::Cell, rc::Rc, sync::Arc};

use gpui::{
    AppContext as _, Application, Bounds, Context, InteractiveElement as _, IntoElement,
    NoopTextSystem, ParentElement as _, Pixels, PlatformHeadlessRenderer, Render,
    StatefulInteractiveElement as _, Styled as _, Window, WindowOptions, div, headless_platform,
    point, px, size,
};
use gpui_wgpu::WgpuHeadlessRenderer;

fn named_child(name: &'static str, left: f32, width: f32) -> impl IntoElement {
    div()
        .absolute()
        .left(px(left))
        .size(px(width))
        .debug_selector(|| name.to_owned())
}

struct NamedBox;

impl Render for NamedBox {
    fn render(&mut self, _: &mut Window, _: &mut Context<'_, Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(
                div()
                    .absolute()
                    .left(px(10.0))
                    .top(px(20.0))
                    .size(px(30.0))
                    .debug_selector(|| "box".to_owned())
                    .child(div().id("press-me").size(px(6.0)).on_click(|_, _, _| {})),
            )
            .child(
                div()
                    .absolute()
                    .left(px(60.0))
                    .top(px(60.0))
                    .size(px(30.0))
                    .overflow_hidden()
                    .child(named_child("cut", 24.0, 12.0))
                    .child(named_child("hidden", 36.0, 6.0)),
            )
    }
}

#[test]
fn a_headless_app_draws_a_frame_and_runs_its_quit_callbacks() {
    let quit = Rc::new(Cell::new(false));
    let scale = Rc::new(Cell::new(0.0));
    let names = Rc::new(Cell::new(Vec::<(String, Bounds<Pixels>)>::new()));
    let platform = headless_platform(Box::new(|| Ok(None)), Arc::new(NoopTextSystem::new()), 1.5);
    let (on_quit, seen_scale, seen_names) = (quit.clone(), scale.clone(), names.clone());
    let app = Application::with_platform(platform);
    app.on_open_urls(|_| {});
    app.run(move |cx| {
        cx.on_app_quit(move |_| {
            on_quit.set(true);
            async {}
        })
        .detach();
        let open = cx.open_window(WindowOptions::default(), move |window, cx| {
            seen_scale.set(window.scale_factor());
            window.on_next_frame(move |window, cx| {
                let names = window.named_elements();
                seen_names.set(
                    names
                        .map(|element| (element.name().to_owned(), element.visible_bounds()))
                        .collect(),
                );
                cx.quit();
            });
            cx.new(|_| NamedBox)
        });
        cx.spawn(async move |_| open.await.unwrap()).detach();
    });
    assert!(quit.get());
    assert_eq!(scale.get(), 1.5);
    let expected = Bounds::new(point(px(10.0), px(20.0)), size(px(30.0), px(30.0)));
    let press = Bounds::new(point(px(10.0), px(20.0)), size(px(6.0), px(6.0)));
    let names = names.take();
    assert_eq!(names[0], ("box".to_owned(), expected));
    assert_eq!(names[1], ("press-me".to_owned(), press));
    let cut = Bounds::new(point(px(84.0), px(60.0)), size(px(6.0), px(12.0)));
    assert_eq!(names[2], ("cut".to_owned(), cut));
    assert_eq!(names.len(), 3);
}

#[test]
fn the_wgpu_headless_renderer_draws_custom_surfaces() {
    let renderer = match WgpuHeadlessRenderer::new() {
        Ok(renderer) => renderer,
        Err(error) => {
            eprintln!("skipped: no GPU adapter: {error:#}");
            return;
        }
    };
    assert!(renderer.draws_custom_surfaces());
}
