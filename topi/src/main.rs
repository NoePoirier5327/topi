//! Programme de test des fonctionnalitées implémentées dans topi.

use topi::{App, AppLogic, RenderContext, AppContext};
use topi::types::color::Color;

fn main() {
    App::new(
        "Test",
        600, 600,
        AppTest
    ).run();
}

struct AppTest;

impl AppLogic for AppTest {
    fn update(&mut self, _dt: f64, ctxt: &mut AppContext) {
        if ctxt.input.borrow().is_key_pressed(topi::keycode::KEY_ESCAPE) {
            ctxt.send_kill_signal();
        }
    }

    fn display(&self, renderer: &mut RenderContext) {
        renderer.set_stroke_color(&Color::RGBA(150, 150, 255, 255));
        renderer.set_draw_color(&Color::RGBA(150, 255, 150, 255));
        renderer.set_stroke_weight(20);
        renderer.draw_rect(100, 100, 100, 100);
        renderer.draw_circle(200, 200, 50f64);
        renderer.draw_line(50, -100, 50, 700, 10);

        renderer.set_stroke_weight(20);
        renderer.draw_triangle(220, 300, 170, 390, 400, 400);
        renderer.set_draw_color(&topi::types::color::RED);
        renderer.set_stroke_weight(0);
        renderer.draw_circle(220, 300, 5f64);
    }
}
