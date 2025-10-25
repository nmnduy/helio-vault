use gpui::*;
use gpui::prelude::FluentBuilder;
use std::rc::Rc;
use crate::rpc::ClusterType;

/// Helper function to create a network selector component
pub fn network_selector<F>(current_network: ClusterType, on_change: F) -> impl IntoElement
where
    F: Fn(ClusterType, &mut Window, &mut App) + 'static,
{
    let on_change = Rc::new(on_change);

    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .p_2()
        .bg(rgb(0x1a1a1a))
        .rounded_lg()
        .border_1()
        .border_color(rgb(0x404040))
        .child(
            div()
                .text_xs()
                .text_color(rgb(0x666666))
                .px_2()
                .child("NETWORK:")
        )
        .child(network_button(ClusterType::MainnetBeta, "Mainnet", current_network, on_change.clone()))
        .child(network_button(ClusterType::Devnet, "Devnet", current_network, on_change))
}

fn network_button<F>(
    network: ClusterType,
    label: &'static str,
    current_network: ClusterType,
    on_change: Rc<F>,
) -> impl IntoElement
where
    F: Fn(ClusterType, &mut Window, &mut App) + 'static,
{
    let is_active = current_network == network;

    div()
        .id((label, network as u32))
        .px_3()
        .py(px(6.0))
        .rounded_lg()
        .cursor_pointer()
        .when(is_active, |style| {
            style
                .bg(rgb(0x0066cc))
                .text_color(rgb(0xffffff))
                .font_weight(FontWeight::SEMIBOLD)
        })
        .when(!is_active, |style| {
            style
                .bg(rgb(0x2d2d2d))
                .text_color(rgb(0x999999))
                .hover(|style| style.bg(rgb(0x353535)).text_color(rgb(0xcccccc)))
        })
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            on_change(network, window, cx);
        })
        .child(
            div()
                .text_sm()
                .child(label)
        )
}
