use std::f32::consts::TAU;
use std::sync::LazyLock;
use std::time::Instant;

use amane::{Canvas, Center, Color, Full, Path, Rectangle, Shape, Stack, children, shapes};

static LOADER_START: LazyLock<Instant> = LazyLock::new(Instant::now);

/// Uncontained Material Expressive morphing indicator (variant 1).
pub fn loading_indicator(size: f32) -> Canvas {
    loading_indicator_colored(size, Color::from("#6750a4"))
}

/// Contained Material Expressive morphing indicator on a circular disc (variant 2).
pub fn contained_loading_indicator(size: f32) -> Stack {
    contained_loading_indicator_colors(size, Color::from("#3b285c"), Color::from("#d9c6ff"))
}

/// Uncontained indicator with a custom fill color.
pub fn loading_indicator_colored(size: f32, color: Color) -> Canvas {
    amane::request_frame();

    let t = LOADER_START.elapsed().as_secs_f32();
    let center = size * 0.5;
    let base_radius = size * 0.36;

    let cycle = (t * 0.85) % 4.0;
    let (lobes_a, amp_a, lobes_b, amp_b, blend) = if cycle < 1.0 {
        (10.0, 0.13, 5.0, 0.12, smoothstep(0.0, 1.0, cycle))
    } else if cycle < 2.0 {
        (5.0, 0.12, 6.0, 0.15, smoothstep(1.0, 2.0, cycle))
    } else if cycle < 3.0 {
        (6.0, 0.15, 4.0, 0.17, smoothstep(2.0, 3.0, cycle))
    } else {
        (4.0, 0.17, 10.0, 0.13, smoothstep(3.0, 4.0, cycle))
    };

    let rotation = t * 1.15;
    let steps = 96;
    let mut path = Path::new();

    for i in 0..=steps {
        let frac = i as f32 / steps as f32;
        let theta = frac * TAU;
        let angle = theta + rotation;

        let wave_a = (theta * lobes_a + t * 2.2).cos() * amp_a;
        let wave_b = (theta * lobes_b - t * 1.6).cos() * amp_b;
        let modulation = 1.0 + lerp(wave_a, wave_b, blend);

        let r = base_radius * modulation;
        let x = center + angle.cos() * r;
        let y = center + angle.sin() * r;

        path = if i == 0 {
            path.move_to(x, y)
        } else {
            path.line_to(x, y)
        };
    }
    path = path.close();

    Canvas::new()
        .width(size)
        .height(size)
        .shapes(shapes![path.fill(color)])
}

/// Contained indicator with custom morph and container colors.
pub fn contained_loading_indicator_colors(
    size: f32,
    indicator_color: Color,
    container_color: Color,
) -> Stack {
    let disc = Rectangle::new()
        .width(size)
        .height(size)
        .radius(Full)
        .fill(container_color);

    let morph_holder = Rectangle::new()
        .width(size)
        .height(size)
        .align_child(Center, Center)
        .child(loading_indicator_colored(size * 0.72, indicator_color));

    Stack::new(children![disc, morph_holder])
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
