use forgeui_model::{Alignment, FlexDirection, Justification, Layout, WidgetId, WidgetNode};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px, rgb,
};

use super::{ForgeUI, widgets};

pub(super) fn render(
    node: &WidgetNode,
    selected_id: Option<WidgetId>,
    cx: &mut Context<ForgeUI>,
) -> AnyElement {
    render_node(node, selected_id, false, cx)
}

fn render_node(
    node: &WidgetNode,
    selected_id: Option<WidgetId>,
    grow_to_parent: bool,
    cx: &mut Context<ForgeUI>,
) -> AnyElement {
    let child_layout = match node.layout.as_ref() {
        Some(Layout::Flex {
            direction,
            gap,
            align,
            justify,
        }) => (*direction, gap.clamp(0.0, 64.0), *align, *justify),
        _ => (
            FlexDirection::Column,
            8.0,
            Alignment::Stretch,
            Justification::Start,
        ),
    };
    let children = node
        .children
        .iter()
        .map(|child| render_node(child, selected_id, child_layout.0 == FlexDirection::Row, cx))
        .collect::<Vec<_>>();

    let mut child_area = div().flex().gap(px(child_layout.1));
    child_area = match child_layout.0 {
        FlexDirection::Row => child_area.flex_row(),
        FlexDirection::Column => child_area.flex_col(),
    };
    child_area = match child_layout.2 {
        Alignment::Start => child_area.items_start(),
        Alignment::Center => child_area.items_center(),
        Alignment::End => child_area.items_end(),
        Alignment::Stretch => child_area.items_stretch(),
    };
    child_area = match child_layout.3 {
        Justification::Start => child_area.justify_start(),
        Justification::Center => child_area.justify_center(),
        Justification::End => child_area.justify_end(),
        Justification::SpaceBetween => child_area.justify_between(),
        Justification::SpaceAround => child_area.justify_around(),
        Justification::SpaceEvenly => child_area.justify_evenly(),
    };
    let child_area = child_area.w_full().children(children).into_any_element();
    let body = widgets::render_widget_body(node, child_area);

    let id = node.id;
    let selected = selected_id == Some(id);
    let mut wrapper = div()
        .p_1()
        .rounded_lg()
        .border_2()
        .border_color(if selected {
            rgb(0x89b4fa)
        } else {
            rgb(0x181825)
        })
        .bg(if selected {
            rgb(0x313b52)
        } else {
            rgb(0x181825)
        });
    wrapper = if grow_to_parent {
        wrapper.flex_1()
    } else {
        wrapper.w_full()
    };

    wrapper
        .child(body)
        .id(format!("preview-{id:?}"))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.editor.select_widget(Some(id));
            cx.stop_propagation();
            cx.notify();
        }))
        .into_any_element()
}
