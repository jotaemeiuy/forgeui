use forgeui_model::WidgetType;
use forgeui_widgets::WidgetRegistry;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px, rgb,
};

use super::{ForgeUI, document};

pub(super) fn render(
    registry: &WidgetRegistry,
    width: f32,
    cx: &mut Context<ForgeUI>,
) -> AnyElement {
    let mut items: Vec<_> = registry
        .iter()
        .map(|definition| {
            (
                format!("{:?}", definition.category),
                definition.display_name.clone(),
                definition.widget_type.clone(),
            )
        })
        .collect();
    items.sort_by(|(category_a, name_a, _), (category_b, name_b, _)| {
        document::category_rank(category_a)
            .cmp(&document::category_rank(category_b))
            .then_with(|| name_a.cmp(name_b))
    });

    let mut groups: Vec<(String, Vec<(String, WidgetType)>)> = Vec::new();
    for (category, name, widget_type) in items {
        if let Some((last_category, names)) = groups.last_mut() {
            if last_category == &category {
                names.push((name, widget_type));
                continue;
            }
        }
        groups.push((category, vec![(name, widget_type)]));
    }

    div()
        .w(px(width))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap_3()
        .p_3()
        .bg(rgb(0x181825))
        .border_r_1()
        .border_color(rgb(0x45475a))
        .child(
            div()
                .text_size(gpui::px(16.0))
                .text_color(rgb(0xcba6f7))
                .child("Widget Palette"),
        )
        .children(groups.into_iter().map(|(category, widgets)| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .py_1()
                .child(div().text_xs().text_color(rgb(0x89b4fa)).child(category))
                .children(widgets.into_iter().map(|(name, widget_type)| {
                    div()
                        .text_sm()
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .bg(rgb(0x313244))
                        .child(name)
                        .id(format!("palette-{}", widget_type.0))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.insert_widget(widget_type.clone());
                            cx.notify();
                        }))
                }))
        }))
        .into_any_element()
}
