use crate::components::svg_icon::SvgIcon;
use crate::context::authentication_context::use_authentication;
use crate::libs::tool::{content_to_local, snap};
use crate::models::gauge::{Gauge, GaugeCategory, GaugeShape, GaugeTransform, NewGauge};
use crate::server::authentication::check_logout;
use crate::server::gauge::{
    create_gauge, delete_gauge, load_gauge_categories, load_gauges, update_gauge_points,
    update_gauge_properties, update_gauge_transform,
};
use leptos::ev::{MouseEvent, WheelEvent};
use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::collections::HashMap;
use web_sys::TouchEvent;

const ZOOM_FACTOR: f64 = 0.1;
const MIN_SCALE: f64 = 0.2;
const MAX_SCALE: f64 = 2.0;
const DEFAULT_SCALE: f64 = 1.0;
const PLAN_IMAGE_WIDTH: f64 = 5000.0;
const PLAN_IMAGE_HEIGHT: f64 = 5000.0;
const GAUGE_RESIZE_UNIT: i64 = 3;
const SNAP_ANGLE: i64 = 3;

#[derive(Clone)]
pub enum InteractionState {
    Idle,
    Dragging,
    Zooming,
}

fn gauge_color(categories: &HashMap<String, GaugeCategory>, category: &str) -> String {
    categories
        .get(category)
        .map(|c| c.color.clone())
        .unwrap_or_else(|| "#ffffff".to_string())
}

fn get_touch_distance(touch1: &web_sys::Touch, touch2: &web_sys::Touch) -> f64 {
    let dx = (touch2.client_x() - touch1.client_x()) as f64;
    let dy = (touch2.client_y() - touch1.client_y()) as f64;
    (dx * dx + dy * dy).sqrt()
}

fn get_touch_center(touch1: &web_sys::Touch, touch2: &web_sys::Touch) -> (f64, f64) {
    let center_x = ((touch1.client_x() + touch2.client_x()) as f64) / 2.0;
    let center_y = ((touch1.client_y() + touch2.client_y()) as f64) / 2.0;
    (center_x, center_y)
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum GaugeAction {
    None,
    Move {
        id: i64,
        offset_x: f64,
        offset_y: f64,
    },
    Rotate {
        id: i64,
        center_x: f64,
        center_y: f64,
    },
    Resize {
        id: i64,
        anchor: ResizeAnchor,
        start_mouse_x: f64,
        start_mouse_y: f64,
        start_x: f64,
        start_y: f64,
        start_width: i64,
        start_height: i64,
    },
    EditPoint {
        id: i64,
        index: usize,
    },
}

#[derive(Clone, Debug, Default)]
pub struct NewGaugeForm {
    pub name: String,
    pub category: String,
    pub number: i64,
    pub width_px: i64,
    pub height_px: i64,
    pub shape: String,
}

impl NewGaugeForm {
    pub fn reset() -> Self {
        Self {
            name: String::new(),
            category: "A".into(),
            number: 0,
            width_px: 40,
            height_px: 40,
            shape: "rectangle".to_string(),
        }
    }
}

#[component]
pub fn PlanEditor() -> impl IntoView {
    stylance::import_style!(
        #[allow(dead_code)]
        style,
        "style/plan_view.module.scss"
    );

    let gauges_resource: LocalResource<Result<Vec<Gauge>, ServerFnError>> =
        LocalResource::new(|| async { load_gauges().await });

    let gauges: RwSignal<Vec<RwSignal<Gauge>>> = RwSignal::new(Vec::new());

    Effect::new(move || {
        if let Some(Ok(loaded)) = gauges_resource.get() {
            gauges.set(loaded.into_iter().map(RwSignal::new).collect());
        }
    });

    let categories: RwSignal<HashMap<String, GaugeCategory>> = RwSignal::new(HashMap::new());
    let gauge_categories = LocalResource::new(|| async { load_gauge_categories().await.ok() });
    Effect::new(move || {
        if let Some(Some(loaded)) = gauge_categories.get() {
            categories.set(loaded);
        }
    });

    let selected_id = RwSignal::new(None::<i64>);

    let selected_signal: Memo<Option<RwSignal<Gauge>>> = Memo::new(move |_| {
        selected_id.get().and_then(|id| {
            gauges
                .get()
                .iter()
                .find(|gs| gs.with_untracked(|g| g.id) == id)
                .copied()
        })
    });

    let edit_mode = RwSignal::new(false);
    let watering_mode = RwSignal::new(false);
    let pending_gauge = RwSignal::new(None::<(f64, f64)>);
    let new_gauge = RwSignal::new(NewGaugeForm::reset());

    view! {
        <div class=style::plan_editor>
            <Toolbox edit_mode=edit_mode watering_mode=watering_mode/>
            <Map
                gauges_resource=gauges_resource
                gauges=gauges
                selected_id=selected_id
                edit_mode=edit_mode
                watering_mode=watering_mode
                pending_gauge=pending_gauge
                new_gauge=new_gauge
                categories=categories
            />
            <ActionBox
                edit_mode=edit_mode
                pending_gauge=pending_gauge
                new_gauge=new_gauge
                gauges=gauges
                selected_id=selected_id
                selected_signal=selected_signal
                categories=categories
            />
            /*<GaugeTable gauges=gauges selected_id=selected_id categories=categories/>*/
        </div>
    }
    .into_any()
}

#[component]
pub fn Toolbox(edit_mode: RwSignal<bool>, watering_mode: RwSignal<bool>) -> impl IntoView {
    stylance::import_style!(
        #[allow(dead_code)]
        style,
        "style/plan_view.module.scss"
    );

    let auth = use_authentication();

    let toggle_edit_mode = move |_| {
        edit_mode.update(|p| *p = !*p);
        if edit_mode.get_untracked() {
            watering_mode.set(false);
        }
    };

    let toggle_watering_mode = move |_| {
        watering_mode.update(|w| *w = !*w);
        if watering_mode.get_untracked() {
            edit_mode.set(false);
        }
    };

    let logout = move |_| {
        spawn_local(async move {
            let _ = check_logout().await;
            auth.clear();
            let _ = window().location().reload();
        });
    };

    view! {
        <div class=style::toolbar>
            <button
                class={move || {
                    if edit_mode.get() {
                        format!("{} {}", style::toolbar_btn, style::toolbar_btn_active)
                    } else {
                        style::toolbar_btn.to_string()
                    }
                }}
                on:click=toggle_edit_mode
            >
                {move || if edit_mode.get() { "Quitter l'édition" } else { "Éditer la map" }}
            </button>
            <button
                class={move || {
                    if watering_mode.get() {
                        format!("{} {}", style::toolbar_btn, style::toolbar_btn_active)
                    } else {
                        style::toolbar_btn.to_string()
                    }
                }}
                on:click=toggle_watering_mode
            >
                "Arrosage"
            </button>

            <button class=style::toolbar_btn>
                "Utilisateurs"
            </button>

            <button class=style::toolbar_btn on:click=logout>
                "Déconnexion"
            </button>
        </div>
    }
}

#[component]
fn Map(
    gauges_resource: LocalResource<Result<Vec<Gauge>, ServerFnError>>,
    gauges: RwSignal<Vec<RwSignal<Gauge>>>,
    selected_id: RwSignal<Option<i64>>,
    edit_mode: RwSignal<bool>,
    watering_mode: RwSignal<bool>,
    pending_gauge: RwSignal<Option<(f64, f64)>>,
    new_gauge: RwSignal<NewGaugeForm>,
    categories: RwSignal<HashMap<String, GaugeCategory>>,
) -> impl IntoView {
    stylance::import_style!(
        #[allow(dead_code)]
        style,
        "style/plan_view.module.scss"
    );

    let active_action = RwSignal::new(GaugeAction::None);

    let find_gauge_signal = move |id: i64| -> Option<RwSignal<Gauge>> {
        gauges
            .get_untracked()
            .iter()
            .find(|gs| gs.with_untracked(|g| g.id) == id)
            .copied()
    };

    let map_content_ref: NodeRef<Div> = NodeRef::new();
    let map_container_ref: NodeRef<Div> = NodeRef::new();
    let is_dragging = StoredValue::new(false);
    let pointer_moved = StoredValue::new(false);
    let drag_start_x = StoredValue::new(0.0);
    let drag_start_y = StoredValue::new(0.0);
    let container_left = StoredValue::new(0.0);
    let container_top = StoredValue::new(0.0);
    let scale = StoredValue::new(DEFAULT_SCALE);
    let is_animation_pending = StoredValue::new(false);
    let touch_start_y = RwSignal::new(0.0);
    let touch_start_x = RwSignal::new(0.0);
    let last_touch_center = RwSignal::new((0.0, 0.0));
    let is_pinching = RwSignal::new(false);
    let state = RwSignal::new(InteractionState::Idle);
    let initial_touch_distance = RwSignal::new(0.0);

    let update_transform = move || {
        if let Some(container) = map_content_ref.get_untracked() {
            let left = container_left.get_value();
            let top = container_top.get_value();
            let zoom = scale.get_value();
            container.style(format!(
                "transform : translate3d({}px, {}px, 0px) scale3d({}, {}, 1) !important;width: {}px;height: {}px;",
                left, top, zoom, zoom,PLAN_IMAGE_WIDTH,PLAN_IMAGE_HEIGHT
            ));
        }
    };

    Effect::new(move || {
        update_transform();
    });
    let screen_to_content = move |client_x: f64, client_y: f64| -> (f64, f64) {
        if let Some(container) = map_container_ref.get_untracked() {
            let rect = container.get_bounding_client_rect();
            let x = (client_x - rect.left() - container_left.get_value()) / scale.get_value();
            let y = (client_y - rect.top() - container_top.get_value()) / scale.get_value();
            (x, y)
        } else {
            (0.0, 0.0)
        }
    };

    let handle_touch_start = move |event: TouchEvent| {
        event.prevent_default();
        if active_action.get_untracked() != GaugeAction::None {
            return;
        }

        let touches = event.touches();

        if touches.length() == 1 {
            if let Some(touch) = touches.get(0) {
                touch_start_y.set(touch.client_y() as f64);
                touch_start_x.set(touch.client_x() as f64);
                drag_start_x.set_value(touch.client_x() as f64 - container_left.get_value());
                drag_start_y.set_value(touch.client_y() as f64 - container_top.get_value());
                is_dragging.set_value(true);
                pointer_moved.set_value(false);
                is_pinching.set(false);
                state.set(InteractionState::Dragging);
            }
        } else if touches.length() == 2 {
            if let (Some(touch1), Some(touch2)) = (touches.get(0), touches.get(1)) {
                is_dragging.set_value(false);
                is_pinching.set(true);
                state.set(InteractionState::Zooming);

                let distance = get_touch_distance(&touch1, &touch2);
                initial_touch_distance.set(distance);

                let center = get_touch_center(&touch1, &touch2);
                last_touch_center.set(center);
            }
        }
    };
    let handle_touch_move = move |event: TouchEvent| {
        event.prevent_default();

        let touches = event.touches();

        if touches.length() == 1 && is_dragging.get_value() && !is_pinching.get() {
            if let Some(touch) = touches.get(0) {
                let touch_y = touch.client_y() as f64;
                let touch_x = touch.client_x() as f64;

                if (touch_x - touch_start_x.get()).abs() > 4.0
                    || (touch_y - touch_start_y.get()).abs() > 4.0
                {
                    pointer_moved.set_value(true);
                }

                let new_left = touch_x - drag_start_x.get_value();
                let new_top = touch_y - drag_start_y.get_value();

                if !is_animation_pending.get_value() {
                    is_animation_pending.set_value(true);
                    request_animation_frame(move || {
                        container_left.set_value(new_left);
                        container_top.set_value(new_top);
                        update_transform();
                        is_animation_pending.set_value(false);
                    });
                }
            }
        } else if touches.length() == 2 && is_pinching.get() {
            if let (Some(touch1), Some(touch2)) = (touches.get(0), touches.get(1)) {
                let current_distance = get_touch_distance(&touch1, &touch2);
                let initial_distance = initial_touch_distance.get();

                if initial_distance > 0.0 {
                    let scale_change = current_distance / initial_distance;
                    let current_scale = scale.get_value();
                    let new_scale = (current_scale * scale_change).clamp(MIN_SCALE, MAX_SCALE);

                    let current_center = get_touch_center(&touch1, &touch2);
                    let last_center = last_touch_center.get();

                    if let Some(container_elem) = map_container_ref.get_untracked() {
                        let rect = container_elem.get_bounding_client_rect();
                        let zoom_point_x = current_center.0 - rect.left();
                        let zoom_point_y = current_center.1 - rect.top();

                        let scale_delta = new_scale / current_scale;
                        let old_left = container_left.get_value();
                        let old_top = container_top.get_value();

                        let new_left = zoom_point_x - (zoom_point_x - old_left) * scale_delta;
                        let new_top = zoom_point_y - (zoom_point_y - old_top) * scale_delta;

                        let pan_x = current_center.0 - last_center.0;
                        let pan_y = current_center.1 - last_center.1;

                        if !is_animation_pending.get_value() {
                            is_animation_pending.set_value(true);
                            request_animation_frame(move || {
                                scale.set_value(new_scale);
                                container_left.set_value(new_left + pan_x);
                                container_top.set_value(new_top + pan_y);
                                update_transform();
                                is_animation_pending.set_value(false);
                            });
                        }
                    }

                    initial_touch_distance.set(current_distance);
                    last_touch_center.set(current_center);
                }
            }
        }
    };
    let handle_touch_end = move |event: TouchEvent| {
        event.prevent_default();

        let was_pinching = is_pinching.get();
        let moved = pointer_moved.get_value();

        if !was_pinching && !moved && edit_mode.get_untracked() {
            if let Some(touch) = event.changed_touches().get(0) {
                let (x, y) = screen_to_content(touch.client_x() as f64, touch.client_y() as f64);
                pending_gauge.set(Some((x, y)));
            }
        }

        is_dragging.set_value(false);
        is_pinching.set(false);
        state.set(InteractionState::Idle);
        initial_touch_distance.set(0.0);
    };
    let handle_zoom = move |event: WheelEvent| {
        event.prevent_default();
        let delta = if event.delta_y() > 0.0 {
            -ZOOM_FACTOR
        } else {
            ZOOM_FACTOR
        };
        let new_scale = (scale.get_value() + delta).clamp(MIN_SCALE, MAX_SCALE);

        if let Some(container) = map_container_ref.get_untracked() {
            let rect = container.get_bounding_client_rect();
            let mouse_x = event.client_x() as f64 - rect.left();
            let mouse_y = event.client_y() as f64 - rect.top();

            let scale_ratio = new_scale / scale.get_value();
            let old_left = container_left.get_value();
            let old_top = container_top.get_value();

            container_left.set_value(mouse_x - (mouse_x - old_left) * scale_ratio);
            container_top.set_value(mouse_y - (mouse_y - old_top) * scale_ratio);
            scale.set_value(new_scale);
            update_transform();
        }
    };
    let handle_pan_start = move |event: MouseEvent| {
        event.prevent_default();
        if active_action.get_untracked() != GaugeAction::None {
            return;
        }
        is_dragging.set_value(true);
        pointer_moved.set_value(false);
        drag_start_x.set_value(event.client_x() as f64 - container_left.get_value());
        drag_start_y.set_value(event.client_y() as f64 - container_top.get_value());
    };
    let handle_content_mouse_move = move |event: MouseEvent| {
        event.prevent_default();
        if !is_animation_pending.get_value() {
            is_animation_pending.set_value(true);
            request_animation_frame(move || {
                match active_action.get_untracked() {
                    GaugeAction::Move {
                        id,
                        offset_x,
                        offset_y,
                    } => {
                        let (content_x, content_y) =
                            screen_to_content(event.client_x() as f64, event.client_y() as f64);
                        if let Some(gs) = find_gauge_signal(id) {
                            gs.update(|g| {
                                g.x = content_x - offset_x;
                                g.y = content_y - offset_y;
                            });
                        }
                    }
                    GaugeAction::Rotate {
                        id,
                        center_x,
                        center_y,
                    } => {
                        let (content_x, content_y) =
                            screen_to_content(event.client_x() as f64, event.client_y() as f64);
                        let angle = ((content_y - center_y)
                            .atan2(content_x - center_x)
                            .to_degrees()
                            + 90.0)
                            .rem_euclid(360.0) as i64;

                        if let Some(gs) = find_gauge_signal(id) {
                            gs.update(|g| g.rotation = snap(angle, SNAP_ANGLE).rem_euclid(360));
                        }
                    }
                    GaugeAction::Resize {
                        id,
                        anchor,
                        start_mouse_x,
                        start_mouse_y,
                        start_x,
                        start_y,
                        start_width,
                        start_height,
                    } => {
                        let (mx, my) =
                            screen_to_content(event.client_x() as f64, event.client_y() as f64);
                        let dx = mx - start_mouse_x;
                        let dy = my - start_mouse_y;
                        let (new_x, new_y, new_w, new_h) = anchor.apply(
                            dx,
                            dy,
                            start_x,
                            start_y,
                            start_width as f64,
                            start_height as f64,
                        );

                        if let Some(gs) = find_gauge_signal(id) {
                            gs.update(|g| {
                                g.width_px =
                                    snap(new_w.clamp(10.0, 1000.0) as i64, GAUGE_RESIZE_UNIT);
                                g.height_px =
                                    snap(new_h.clamp(10.0, 1000.0) as i64, GAUGE_RESIZE_UNIT);
                                g.x = new_x;
                                g.y = new_y;
                            });
                        }
                    }
                    GaugeAction::EditPoint { id, index } => {
                        let (content_x, content_y) =
                            screen_to_content(event.client_x() as f64, event.client_y() as f64);
                        if let Some(gs) = find_gauge_signal(id) {
                            gs.update(|g| {
                                let (lx, ly) = content_to_local(content_x, content_y, g);
                                let w = g.width_px as f64;
                                let h = g.height_px as f64;
                                if w > 0.0 && h > 0.0 {
                                    g.set_point(index, lx / w, ly / h);
                                }
                            });
                        }
                    }
                    GaugeAction::None => {
                        if is_dragging.get_value() {
                            pointer_moved.set_value(true);
                            let new_left = event.client_x() as f64 - drag_start_x.get_value();
                            let new_top = event.client_y() as f64 - drag_start_y.get_value();
                            container_left.set_value(new_left);
                            container_top.set_value(new_top);
                            update_transform();
                        }
                    }
                }
                is_animation_pending.set_value(false);
            });
        }
    };
    let handle_content_mouse_up = move |_event: MouseEvent| {
        let action = active_action.get_untracked();
        active_action.set(GaugeAction::None);

        let id = match action {
            GaugeAction::Move { id, .. } => Some(id),
            GaugeAction::Rotate { id, .. } => Some(id),
            GaugeAction::Resize { id, .. } => Some(id),
            GaugeAction::EditPoint { id, .. } => Some(id),
            GaugeAction::None => None,
        };

        if let Some(id) = id {
            if let Some(gs) = find_gauge_signal(id) {
                let g = gs.get_untracked();
                let is_point_edit = matches!(action, GaugeAction::EditPoint { .. });
                spawn_local(async move {
                    let transform_fut = update_gauge_transform(GaugeTransform {
                        id: g.id,
                        x: g.x,
                        y: g.y,
                        rotation: g.rotation,
                        width_px: g.width_px,
                        height_px: g.height_px,
                    });
                    if is_point_edit {
                        let _ = futures::join!(
                            transform_fut,
                            update_gauge_points(g.id, g.custom_points.clone())
                        );
                    } else {
                        let _ = transform_fut.await;
                    }
                });
            }
        } else {
            is_dragging.set_value(false);
        }
    };
    let handle_canvas_click = move |event: MouseEvent| {
        if edit_mode.get_untracked() && !pointer_moved.get_value() {
            let (x, y) = screen_to_content(event.client_x() as f64, event.client_y() as f64);
            pending_gauge.set(Some((x, y)));
        }
    };

    view! {
        <div node_ref=map_container_ref class=style::plan_viewport on:wheel=handle_zoom>
                <div
                    node_ref=map_content_ref
                    class=style::plan_canvas
                    on:mousedown=handle_pan_start
                    on:mousemove=handle_content_mouse_move
                    on:mouseup=handle_content_mouse_up
                    on:mouseleave=handle_content_mouse_up
                    on:click=handle_canvas_click
                    on:touchstart=handle_touch_start
                    on:touchmove=handle_touch_move
                    on:touchend=handle_touch_end
                    on:touchcancel=handle_touch_end
                    role="button"
                    aria-label="Plan interactif"
                    tabindex="0"
                >
                <img class=style::plan_background
                    style=format!("width:{}px; height:{}px; max-width:none;", PLAN_IMAGE_WIDTH, PLAN_IMAGE_HEIGHT)
                    src="/plan-pep-maf-ext.png"
                    alt="Plan PEP / MAF / EXT" />

                    <Show
                        when=move || gauges_resource.get().is_some()
                        fallback=move || {
                            view! {
                                <div class=style::loading>
                                    "Chargement du plan..."
                                </div>
                            }
                            .into_any()
                        }
                    >
                        <svg
                            class=style::gauges_layer
                            width=PLAN_IMAGE_WIDTH
                            height=PLAN_IMAGE_HEIGHT
                            style=format!("width:{}px; height:{}px; max-width:none;", PLAN_IMAGE_WIDTH, PLAN_IMAGE_HEIGHT)
                            viewBox=format!("0 0 {} {}", PLAN_IMAGE_WIDTH, PLAN_IMAGE_HEIGHT)
                        >
                            <For
                                each=move || gauges.get()
                                key=|gs| gs.get_untracked().id
                                children=move |gs| {
                                    view! {
                                        <GaugeView
                                            gs=gs
                                            selected_id=selected_id
                                            edit_mode=edit_mode
                                            categories=categories
                                            active_action=active_action
                                            find_gauge_signal=find_gauge_signal
                                            screen_to_content=screen_to_content
                                        />
                                    }
                                    .into_any()
                                }
                            />
                        </svg>
                    </Show>
                    {move || pending_gauge.get().map(|(x, y)| {
                        view! {
                            <div
                                class=style::gauge_ghost
                                style={move || format!(
                                    "left: {}px; top: {}px; width: {}px; height: {}px; background-color: {};",
                                    x, y, new_gauge.get().width_px, new_gauge.get().height_px,
                                    categories.with(|m| gauge_color(m, &new_gauge.get().category))
                                )}
                            />
                        }
                        .into_any()
                    })}
                </div>
            </div>
    }
        .into_any()
}

#[component]
fn GaugeView<F1, F2>(
    gs: RwSignal<Gauge>,
    selected_id: RwSignal<Option<i64>>,
    edit_mode: RwSignal<bool>,
    categories: RwSignal<HashMap<String, GaugeCategory>>,
    active_action: RwSignal<GaugeAction>,
    find_gauge_signal: F1,
    screen_to_content: F2,
) -> impl IntoView
where
    F1: Fn(i64) -> Option<RwSignal<Gauge>> + Copy + Send + 'static,
    F2: Fn(f64, f64) -> (f64, f64) + Copy + Send + 'static,
{
    stylance::import_style!(
        #[allow(dead_code)]
        style,
        "style/plan_view.module.scss"
    );

    let start_move = move |id: i64, event: MouseEvent| {
        if !edit_mode.get_untracked() {
            return;
        }
        event.stop_propagation();
        event.prevent_default();
        selected_id.set(Some(id));
        if let Some(gs) = find_gauge_signal(id) {
            let g = gs.get_untracked();
            let (content_x, content_y) =
                screen_to_content(event.client_x() as f64, event.client_y() as f64);
            active_action.set(GaugeAction::Move {
                id,
                offset_x: content_x - g.x,
                offset_y: content_y - g.y,
            });
        }
    };
    let start_rotate = move |id: i64, event: MouseEvent| {
        if !edit_mode.get_untracked() {
            return;
        }
        event.stop_propagation();
        event.prevent_default();
        if let Some(gs) = find_gauge_signal(id) {
            let g = gs.get_untracked();
            active_action.set(GaugeAction::Rotate {
                id,
                center_x: g.x + g.width_px as f64 / 2.0,
                center_y: g.y + g.height_px as f64 / 2.0,
            });
        }
    };
    let start_resize = move |id: i64, anchor: ResizeAnchor, event: MouseEvent| {
        if !edit_mode.get_untracked() {
            return;
        }
        event.stop_propagation();
        event.prevent_default();
        if let Some(gs) = find_gauge_signal(id) {
            let g = gs.get_untracked();
            let (mx, my) = screen_to_content(event.client_x() as f64, event.client_y() as f64);
            active_action.set(GaugeAction::Resize {
                id,
                anchor,
                start_mouse_x: mx,
                start_mouse_y: my,
                start_x: g.x,
                start_y: g.y,
                start_width: g.width_px,
                start_height: g.height_px,
            });
        }
    };
    let start_edit_point = move |id: i64, index: usize, event: MouseEvent| {
        if !edit_mode.get_untracked() {
            return;
        }
        event.stop_propagation();
        event.prevent_default();
        selected_id.set(Some(id));
        active_action.set(GaugeAction::EditPoint { id, index });
    };
    let id = gs.get_untracked().id;
    let appearance = Memo::new(move |_| {
        gs.with(|g| {
            (
                g.shape.clone(),
                g.width_px,
                g.height_px,
                categories.with(|m| gauge_color(m, &g.category)),
            )
        })
    });

    view! {
        <g
            class={move || if selected_id.get() == Some(id) {
                format!("{} {}", style::gauge, style::gauge_selected)
            } else {
                style::gauge.to_string()
            }}
            transform=move || {
                let g = gs.get();
                let (w, h) = (g.width_px as f64, g.height_px as f64);
                format!("translate({},{}) rotate({},{},{})", g.x, g.y, g.rotation, w / 2.0, h / 2.0)
            }
            on:mousedown=move |ev: MouseEvent| start_move(id, ev)
            on:click=move |ev: MouseEvent| { ev.stop_propagation(); selected_id.set(Some(id)); }
        >

            {move || {
                let (shape, w, h, fill) = appearance.get();
                let (w, h) = (w as f64, h as f64);
                match GaugeShape::parse(&shape) {
                    GaugeShape::Circle => view! { <ellipse cx=w/2.0 cy=h/2.0 rx=w/2.0 ry=h/2.0 style=format!("fill:{fill}")/> }.into_any(),
                    GaugeShape::Rectangle => view! { <rect width=w height=h rx=2 style=format!("fill:{fill}")/> }.into_any(),
                    GaugeShape::Triangle | GaugeShape::LShape | GaugeShape::TShape => {
                        let points = gs.get_untracked().points_attr();
                        view! { <polygon points=points style=format!("fill:{fill}")/> }.into_any()
                    }
                }
            }}

            {move || (selected_id.get() == Some(id) && edit_mode.get()).then(move || {
                let g = gs.get();
                let (w, h) = (g.width_px as f64, g.height_px as f64);
                let shape = GaugeShape::parse(&g.shape);

                let corners: Vec<(f64, f64, ResizeAnchor)> = if shape == GaugeShape::Triangle {
                    vec![]
                } else {
                    vec![
                        (0.0, 0.0, ResizeAnchor::TopLeft),
                        (w, 0.0, ResizeAnchor::TopRight),
                        (0.0, h, ResizeAnchor::BottomLeft),
                        (w, h, ResizeAnchor::BottomRight),
                    ]
                };

                let outline = g.effective_points_frac().unwrap_or_default();
                let point_handles: Vec<(f64, f64, usize)> = shape
                    .control_point_indices()
                    .into_iter()
                    .filter_map(|i| outline.get(i).map(|(fx, fy)| (fx * w, fy * h, i)))
                    .collect();

                view! {
                    <circle class=style::rotate_handle cx=w / 2.0 cy=-22.0 r=3
                        on:mousedown=move |ev: MouseEvent| start_rotate(id, ev)/>

                    {corners.into_iter().map(|(hx, hy, anchor)| {
                        view! {
                            <circle
                                class=style::resize_handle
                                cx=hx cy=hy r=3
                                style=format!("cursor:{}", anchor.cursor())
                                on:mousedown=move |ev: MouseEvent| start_resize(id, anchor, ev)
                            />
                        }
                    }).collect_view()}

                    {point_handles.into_iter().map(|(hx, hy, index)| {
                        view! {
                            <circle
                                class=style::point_handle
                                cx=hx cy=hy r=4
                                on:mousedown=move |ev: MouseEvent| start_edit_point(id, index, ev)
                            />
                        }
                    }).collect_view()}
                }
                .into_any()
            })}
        </g>
        <text
            x=move || {
                let g = gs.get();
                g.x + g.width_px as f64 / 2.0
            }
            y=move || {
                let g = gs.get();
                g.y + g.height_px as f64 / 2.0
            }
            text-anchor="middle"
            dominant-baseline="central"
            style=move || {
                let g = gs.get();
                let font = (g.width_px.min(g.height_px) as f64 * 0.28).clamp(6.0, 18.0);
                format!("font-size:{}px;", font)
            }
            class=style::gauge_labels
        >
            <tspan
                x=move || {
                    let g = gs.get();
                    g.x + g.width_px as f64 / 2.0
                }
                dy="-0.3em"
            >
                {move || gs.get().name.clone()}
            </tspan>

            <tspan
                x=move || {
                    let g = gs.get();
                    g.x + g.width_px as f64 / 2.0
                }
                dy="1.1em"
                class=style::gauge_code
            >
                {move || gs.get().code()}
            </tspan>
        </text>
    }
        .into_any()
}

#[component]
pub fn ActionBox(
    edit_mode: RwSignal<bool>,
    pending_gauge: RwSignal<Option<(f64, f64)>>,
    new_gauge: RwSignal<NewGaugeForm>,
    gauges: RwSignal<Vec<RwSignal<Gauge>>>,
    selected_id: RwSignal<Option<i64>>,
    selected_signal: Memo<Option<RwSignal<Gauge>>>,
    categories: RwSignal<HashMap<String, GaugeCategory>>,
) -> impl IntoView {
    stylance::import_style!(
        #[allow(dead_code)]
        style,
        "style/plan_view.module.scss"
    );

    let confirm_new_gauge = move |_| {
        if !edit_mode.get_untracked() {
            return;
        }
        if let Some((x, y)) = pending_gauge.get_untracked() {
            let form = new_gauge.get_untracked();
            let name = if form.name.trim().is_empty() {
                None
            } else {
                Some(form.name)
            };

            let payload = NewGauge {
                x,
                y,
                name,
                category: form.category,
                number: form.number,
                width_px: form.width_px,
                height_px: form.height_px,
                shape: form.shape,
            };

            spawn_local(async move {
                if let Ok(created) = create_gauge(payload).await {
                    gauges.update(|list| list.push(RwSignal::new(created)));
                }
            });

            pending_gauge.set(None);
            edit_mode.set(false);
            new_gauge.set(NewGaugeForm::reset());
        }
    };
    let cancel_new_gauge = move |_| pending_gauge.set(None);

    view! {
        {move || selected_signal.get().map(|gs| {
            view! {
                <div class=style::panel>
                    <button
                        class=style::exit_button
                        on:click=move |_| selected_id.set(None)
                        aria-label="Cancel new gauge"
                    >
                        <SvgIcon src="/logo/mdi/cross-circle-icon.svg".to_string()/>
                    </button>
                    <h3 class=style::title>"Modifier la jauge " {move || gs.get().code()}</h3>
                    <label class=style::name>
                        "Nom"
                        <input
                            type="text"
                            prop:value=move || gs.get().name.clone().unwrap_or_default()
                            on:input=move |ev| {
                                let v = event_target_value(&ev);
                                gs.update(|g| g.name = if v.trim().is_empty() { None } else { Some(v) });
                            }
                        />
                    </label>
                    <label class=style::shape>
                        "Forme"
                        <select
                            disabled=move || !edit_mode.get()
                            prop:value=move || gs.get().shape.clone()
                            on:change=move |ev| {
                                let value = event_target_value(&ev);
                                gs.update(|g| {
                                    g.shape = value;
                                    g.reset_points();
                                });
                            }
                        >
                            {GaugeShape::ALL
                                .iter()
                                .map(|shape| {
                                    view! {
                                        <option value={shape.as_str()}>
                                            {shape.label()}
                                        </option>
                                    }
                                })
                                .collect_view()}
                        </select>
                    </label>
                    {move || {
                        let shape = GaugeShape::parse(&gs.get().shape);

                        (edit_mode.get() && (shape == GaugeShape::LShape || shape == GaugeShape::TShape)).then(|| {
                            view! {
                                <div class=style::shape_actions>
                                    <button
                                        type="button"
                                        class=style::toolbar_btn
                                        on:click=move |_| {
                                            gs.update(|g| g.rotate_90());
                                        }
                                    >
                                        <SvgIcon src="/logo/mdi/rotate-icon.svg".to_string()/>
                                    </button>

                                    <button
                                        type="button"
                                        class=style::toolbar_btn
                                        on:click=move |_| {
                                            gs.update(|g| g.flip_horizontal());
                                        }
                                    >
                                        <SvgIcon src="/logo/mdi/mirror-icon.svg".to_string()/>
                                    </button>
                                </div>
                            }
                            .into_any()
                        })
                    }}
                    <label class=style::category>
                        "Catégorie"
                        <select
                            disabled=move || !edit_mode.get()
                            on:change=move |ev| {
                                let v = event_target_value(&ev);
                                gs.update(|g| g.category = v);
                            }
                        >
                            {move || {
                                categories
                                    .get()
                                    .values()
                                    .map(|c| {
                                        let code = c.code.clone();

                                        view! {
                                            <option
                                                value={code.clone()}
                                                selected=move || gs.get().category == code
                                            >
                                                {c.label.clone()}
                                            </option>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </select>
                    </label>
                    <label class=style::number>
                        "Numéro"
                        <input
                            type="number"
                            disabled=move || !edit_mode.get()
                            prop:value=move || gs.get().number.to_string()
                            on:input=move |ev| {
                                if let Ok(v) = event_target_value(&ev).parse() { gs.update(|g| g.number = v); }
                            }
                        />
                    </label>
                    <Show when=move || edit_mode.get()>
                        <button
                            class=style::save_button
                            on:click=move |_| {
                            let g = gs.get_untracked();
                            spawn_local(async move {
                                let _ = futures::join!(
                                    update_gauge_properties(g.id, g.name.clone(), g.category.clone(), g.number, g.shape.clone()),
                                    update_gauge_transform(GaugeTransform {
                                        id: g.id, x: g.x, y: g.y, rotation: g.rotation, width_px: g.width_px, height_px: g.height_px,
                                    }),
                                    update_gauge_points(g.id, g.custom_points.clone()),
                                );
                                 selected_id.set(None);
                            });
                        }>
                            <SvgIcon src="/logo/mdi/save-icon.svg".to_string()/>
                        </button>

                        <button
                            class=style::delete_button
                            on:click=move |_| {
                            let id = gs.get_untracked().id;
                            gauges.update(|list| list.retain(|item| item.get_untracked().id != id));
                            selected_id.set(None);
                            spawn_local(async move { let _ = delete_gauge(id).await; });
                        }>
                            <SvgIcon src="/logo/mdi/trash-icon.svg".to_string()/>
                        </button>
                    </Show>
                </div>
            }
            .into_any()
        })}
        {move || edit_mode.get().then(|| pending_gauge.get().map(|_| {
            view! {
                <div class=style::panel style="grid-template-areas:
                't t t t'
                's n n n'
                'ca ca nu nu'
                's s s s' !important;">
                    <button
                        class=style::exit_button
                        on:click=cancel_new_gauge
                        aria-label="Cancel new gauge"
                    >
                        <SvgIcon src="/logo/mdi/cross-circle-icon.svg".to_string()/>
                    </button>
                    <h3>"Nouvelle jauge"</h3>
                    <label class=style::name>
                        "Nom"
                        <input
                            type="text"
                            placeholder="(optionnel, ex: Bambou)"
                            prop:value=move || new_gauge.get().name.clone()
                            on:input=move |ev| {
                                let value = event_target_value(&ev);
                                new_gauge.update(|g| g.name = value);
                            }
                        />
                    </label>
                    <label class=style::shape>
                        "Forme"
                        <select
                            prop:value=move || new_gauge.get().shape.clone()
                            on:change=move |ev| {
                                let value = event_target_value(&ev);
                                new_gauge.update(|g| g.shape = value);
                            }
                        >
                            {GaugeShape::ALL
                                .iter()
                                .map(|shape| {
                                    view! {
                                        <option value={shape.as_str()}>
                                            {shape.label()}
                                        </option>
                                    }
                                })
                                .collect_view()}
                        </select>
                    </label>
                    <label class=style::category>
                        "Catégorie"
                        <select
                            prop:value=move || new_gauge.get().category.clone()
                            on:change=move |ev| {
                                let value = event_target_value(&ev);
                                new_gauge.update(|g| g.category = value);
                            }
                        >
                            {move || {
                                categories
                                    .get()
                                    .values()
                                    .map(|c| {
                                        view! {
                                            <option value={c.code.clone()}>
                                                {c.label.clone()}
                                            </option>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </select>
                    </label>
                    <label class=style::number>
                        "Numéro"
                        <input
                            type="number"
                            prop:value=move || new_gauge.get().number.to_string()
                            on:input=move |ev| {
                                if let Ok(value) = event_target_value(&ev).parse::<i64>() {
                                    new_gauge.update(|g| g.number = value);
                                }
                            }
                        />
                    </label>
                    <button
                        class=style::save_button
                        on:click=confirm_new_gauge>
                        <SvgIcon src="/logo/mdi/add-circle-icon.svg".to_string()/>
                    </button>
                </div>
            }
            .into_any()
        }))}
    }
        .into_any()
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum ResizeAnchor {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl ResizeAnchor {
    fn apply(self, dx: f64, dy: f64, sx: f64, sy: f64, sw: f64, sh: f64) -> (f64, f64, f64, f64) {
        use ResizeAnchor::*;
        match self {
            BottomRight => (sx, sy, sw + dx, sh + dy),
            BottomLeft => (sx + dx, sy, sw - dx, sh + dy),
            TopRight => (sx, sy + dy, sw + dx, sh - dy),
            TopLeft => (sx + dx, sy + dy, sw - dx, sh - dy),
        }
    }

    fn cursor(self) -> &'static str {
        use ResizeAnchor::*;
        match self {
            TopLeft | BottomRight => "nwse-resize",
            TopRight | BottomLeft => "nesw-resize",
        }
    }
}
