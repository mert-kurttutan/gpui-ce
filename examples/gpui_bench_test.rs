#![cfg_attr(target_family = "wasm", no_main)]

use gpui::{
    AnyElement, App, Bounds, Context, Render, Window, WindowBounds, WindowOptions, div, prelude::*,
    px, rgb, rgba, size,
};
// use gpui_platform::application;
use gpui::Application;

const BOARD_COLUMNS: [&str; 4] = ["Backlog", "In Progress", "Review", "Done"];
const TIMELINE_STEPS: [&str; 8] = [
    "Input", "Update", "Layout", "Draw", "Present", "Idle", "GPU", "Frame",
];
const METRICS: [(&str, &str, u32); 4] = [
    ("Visible rows", "96", 0x2E8B57),
    ("Wide cells", "18", 0x1E88E5),
    ("Nested panes", "6", 0xEF6C00),
    ("Stress level", "High", 0x8E24AA),
];

struct ScrollableShowcase;

impl ScrollableShowcase {
    fn alpha(color: u32, alpha: u8) -> gpui::Rgba {
        rgba((color << 8) | alpha as u32)
    }

    fn render_metric(label: &'static str, value: &'static str, color: u32) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .min_w(px(140.))
            .p_3()
            .bg(rgb(0xFFFFFF))
            .border_1()
            .border_color(Self::alpha(color, 0x59))
            .rounded_md()
            .shadow_lg()
            .child(div().text_xs().text_color(rgb(0x5F6B7A)).child(label))
            .child(
                div()
                    .text_2xl()
                    .text_color(rgb(color))
                    .child(value.to_string()),
            )
            .into_any()
    }

    fn render_chip(label: &'static str, color: u32) -> AnyElement {
        div()
            .px_3()
            .py_1()
            .bg(Self::alpha(color, 0x1F))
            .border_1()
            .border_color(Self::alpha(color, 0x59))
            .rounded_md()
            .text_sm()
            .text_color(rgb(0x21313F))
            .child(label)
            .into_any()
    }

    fn render_timeline_strip() -> AnyElement {
        div()
            .id("timeline-strip")
            .w_full()
            .overflow_scroll()
            .child(div().flex().gap_3().w(px(1800.)).children(
                TIMELINE_STEPS.iter().enumerate().map(|(index, label)| {
                    let accent = match index % 4 {
                        0 => rgb(0x1565C0),
                        1 => rgb(0x2E7D32),
                        2 => rgb(0xEF6C00),
                        _ => rgb(0x6A1B9A),
                    };

                    div()
                        .min_w(px(210.))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_3()
                        .bg(rgb(0xFFFFFF))
                        .border_1()
                        .border_color(Self::alpha(
                            match index % 4 {
                                0 => 0x1565C0,
                                1 => 0x2E7D32,
                                2 => 0xEF6C00,
                                _ => 0x6A1B9A,
                            },
                            0x40,
                        ))
                        .rounded_md()
                        .shadow_lg()
                        .child(
                            div()
                                .flex()
                                .justify_between()
                                .items_center()
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(rgb(0x5F6B7A))
                                        .child(format!("Stage {:02}", index + 1)),
                                )
                                .child(div().text_sm().text_color(accent).child("steady")),
                        )
                        .child(div().text_xl().child((*label).to_string()))
                        .child(
                            div()
                                .h(px(10.))
                                .w_full()
                                .bg(Self::alpha(
                                    match index % 4 {
                                        0 => 0x1565C0,
                                        1 => 0x2E7D32,
                                        2 => 0xEF6C00,
                                        _ => 0x6A1B9A,
                                    },
                                    0x2E,
                                ))
                                .rounded_md()
                                .child(
                                    div()
                                        .h_full()
                                        .w(px(40. + 18. * index as f32))
                                        .bg(accent)
                                        .rounded_md(),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(0x6C7886))
                                .child("Wide strip to exercise horizontal scrolling."),
                        )
                        .into_any()
                }),
            ))
            .into_any()
    }

    fn render_board_column(column_index: usize, name: &'static str) -> AnyElement {
        let accent_hex = match column_index % 4 {
            0 => 0x455A64,
            1 => 0x1565C0,
            2 => 0x2E7D32,
            _ => 0xEF6C00,
        };
        let accent = rgb(accent_hex);

        div()
            .min_w(px(360.))
            .max_w(px(360.))
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .bg(rgb(0xF5F7FA))
            .border_1()
            .border_color(Self::alpha(accent_hex, 0x40))
            .rounded_md()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(div().text_xl().text_color(rgb(0x22303C)).child(name))
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .bg(Self::alpha(accent_hex, 0x1F))
                            .rounded_md()
                            .text_sm()
                            .text_color(accent)
                            .child(format!("{} cards", 8 + column_index)),
                    ),
            )
            .children((0..(8 + column_index)).map(move |card_index| {
                let intensity = 0.08 + 0.02 * (card_index % 4) as f32;
                let wide_chart_width = 620. + 55. * ((card_index + column_index) % 5) as f32;

                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .bg(rgb(0xFFFFFF))
                    .border_1()
                    .border_color(Self::alpha(accent_hex, 0x38))
                    .rounded_md()
                    .shadow_lg()
                    .hover(|this| this.bg(rgb(0xFCFDFF)))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(0x607080))
                                    .child(format!("Row {:02}", card_index + 1)),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(accent)
                                    .child(format!("{} ms", 8 + 3 * card_index)),
                            ),
                    )
                    .child(
                        div()
                            .text_lg()
                            .text_color(rgb(0x22303C))
                            .child(format!(
                                "{} surface with nested horizontal payload",
                                name
                            )),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0x68788A))
                            .child(
                                "This card mixes text, bars, and a wide child row to mimic a real scroll-heavy UI."
                                    .to_string(),
                            ),
                    )
                    .child(
                        div()
                            .h(px(9.))
                            .w_full()
                            .bg(Self::alpha(accent_hex, 0x1F))
                            .rounded_md()
                            .child(
                                div()
                                    .h_full()
                                    .w(px(90. + 18. * ((card_index + column_index) % 9) as f32))
                                    .bg(Self::alpha(
                                        accent_hex,
                                        (255.0 * (0.55 + intensity)).round().clamp(0.0, 255.0)
                                            as u8,
                                    ))
                                    .rounded_md(),
                            ),
                    )
                    .child(
                        div()
                            .id(format!("card-strip-{column_index}-{card_index}"))
                            .overflow_scroll()
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .w(px(wide_chart_width))
                                    .children((0..10).map(move |cell_index| {
                                        let cell_color = match cell_index % 5 {
                                            0 => rgb(0x546E7A),
                                            1 => rgb(0x1E88E5),
                                            2 => rgb(0x43A047),
                                            3 => rgb(0xFB8C00),
                                            _ => rgb(0x8E24AA),
                                        };

                                        div()
                                            .min_w(px(110.))
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .p_2()
                                            .bg(Self::alpha(
                                                match cell_index % 5 {
                                                    0 => 0x546E7A,
                                                    1 => 0x1E88E5,
                                                    2 => 0x43A047,
                                                    3 => 0xFB8C00,
                                                    _ => 0x8E24AA,
                                                },
                                                0x14,
                                            ))
                                            .border_1()
                                            .border_color(Self::alpha(
                                                match cell_index % 5 {
                                                    0 => 0x546E7A,
                                                    1 => 0x1E88E5,
                                                    2 => 0x43A047,
                                                    3 => 0xFB8C00,
                                                    _ => 0x8E24AA,
                                                },
                                                0x33,
                                            ))
                                            .rounded_md()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(0x607080))
                                                    .child(format!("Slice {}", cell_index + 1)),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(rgb(0x22303C))
                                                    .child(format!(
                                                        "{} px",
                                                        128 + 16 * (cell_index + card_index)
                                                    )),
                                            )
                                            .into_any()
                                    })),
                            ),
                    )
                    .into_any()
            }))
            .into_any()
    }
}

impl Render for ScrollableShowcase {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0xE9EEF4))
            .child(
                div()
                    .id("root-scroll")
                    .size_full()
                    .overflow_scroll()
                    .p_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .w_full()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .p_4()
                                    .bg(rgb(0xFFFFFF))
                                    .border_1()
                                    .border_color(rgb(0xCFD8E3))
                                    .rounded_lg()
                                    .shadow_lg()
                                    .child(
                                        div()
                                            .flex()
                                            .justify_between()
                                            .items_center()
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_1()
                                                    .child(
                                                        div()
                                                            .text_2xl()
                                                            .text_color(rgb(0x1F2D3A))
                                                            .child("Scrollable Stress Showcase"),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .text_color(rgb(0x627181))
                                                            .child(
                                                                "Large vertical and horizontal surfaces for reproducing scrolling and frame pacing behavior."
                                                                    .to_string(),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .gap_2()
                                                    .children([
                                                        Self::render_chip("Nested scroll", 0x1565C0),
                                                        Self::render_chip("Wide rows", 0x2E7D32),
                                                        Self::render_chip("Tall board", 0xEF6C00),
                                                    ]),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .gap_3()
                                            .flex_wrap()
                                            .children(METRICS.into_iter().map(
                                                |(label, value, color)| Self::render_metric(label, value, color),
                                            )),
                                    )
                                    .child(Self::render_timeline_strip()),
                            )
                            .child(
                                div()
                                    .id("board-scroll")
                                    .w_full()
                                    .overflow_scroll()
                                    .child(
                                        div()
                                            .flex()
                                            .items_start()
                                            .gap_4()
                                            .w(px(1640.))
                                            .children(
                                                BOARD_COLUMNS.iter().enumerate().map(
                                                    |(column_index, name)| Self::render_board_column(column_index, name),
                                                ),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .p_4()
                                    .bg(rgb(0xFFFFFF))
                                    .border_1()
                                    .border_color(rgb(0xCFD8E3))
                                    .rounded_lg()
                                    .shadow_lg()
                                    .child(
                                        div()
                                            .text_xl()
                                            .text_color(rgb(0x22303C))
                                            .child("Long tail section"),
                                    )
                                    .children((0..24).map(|row_index| {
                                        div()
                                            .flex()
                                            .justify_between()
                                            .items_center()
                                            .gap_4()
                                            .p_3()
                                            .bg(if row_index % 2 == 0 {
                                                rgb(0xF8FAFC)
                                            } else {
                                                rgb(0xFFFFFF)
                                            })
                                            .border_1()
                                            .border_color(rgb(0xE0E6ED))
                                            .rounded_md()
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_1()
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .text_color(rgb(0x607080))
                                                            .child(format!("Trace {:02}", row_index + 1)),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_lg()
                                                            .text_color(rgb(0x22303C))
                                                            .child(format!(
                                                                "Synthetic workload sample {}",
                                                                row_index + 1
                                                            )),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .id(format!("tail-row-{row_index}"))
                                                    .max_w(px(360.))
                                                    .overflow_scroll()
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .gap_2()
                                                            .w(px(760.))
                                                            .children((0..8).map(move |cell_index| {
                                                                div()
                                                                    .min_w(px(84.))
                                                                    .px_3()
                                                                    .py_2()
                                                                    .bg(rgb(0xDCEAF7))
                                                                    .border_1()
                                                                    .border_color(rgb(0xB8CCE0))
                                                                    .rounded_md()
                                                                    .text_sm()
                                                                    .text_color(rgb(0x24415E))
                                                                    .child(format!(
                                                                        "cell-{}-{}",
                                                                        row_index + 1,
                                                                        cell_index + 1
                                                                    ))
                                                                    .into_any()
                                                            })),
                                                    ),
                                            )
                                            .into_any()
                                    })),
                            ),
                    ),
            )
    }
}

fn run_example() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1080.), px(820.)), cx);
        cx.open_window(
            WindowOptions {
                focus: true,
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| ScrollableShowcase),
        )
        .unwrap();
        cx.activate(true);
    });
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    run_example();
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    run_example();
}
