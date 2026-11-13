use std::collections::BTreeSet;

use ajazz_protocol::PhysicalKey;
use ajazz_protocol::families::iot_driver::ChargingState;
use ajazz_protocol::families::iot_driver::lighting::{
    ColorMode, LightingEffect, LightingSettings, MAXIMUM_BRIGHTNESS, MAXIMUM_SPEED, RgbColor,
};
use ajazz_protocol::families::iot_driver::magnetism::{
    KeyModeSetting, MagnetismProfile, TravelParameter, format_millimeters,
};
use gpui::{
    AnyElement, ClickEvent, Context, Hsla, IntoElement, ParentElement, Render, SharedString,
    Styled, Window, div, hsla, prelude::*, px, rgb,
};
use rust_i18n::t;

use crate::device_state::{
    ConnectionMode, KeyboardSnapshot, scan_devices, write_lighting, write_magnetism,
};
use crate::system_layout::{LAYOUT_CHOICES, apply_layout, read_active_layout};
use crate::theme;

const KEY_UNIT_PIXELS: f32 = 46.0;
const KEY_GAP_PIXELS: f32 = 4.0;
const PLATE_PADDING_PIXELS: f32 = 14.0;
const TRAVEL_STEP_HUNDREDTHS: u16 = 10;
const SUPPORTED_LANGUAGES: [(&str, &str); 2] = [("pt-BR", "Português"), ("en", "English")];
const COLOR_PRESETS: [u32; 9] = [
    0xFF0000, 0xFF7A00, 0xFFD400, 0x00D14A, 0x00D5FF, 0x0040FF, 0x8A2BE2, 0xFF2D95, 0xFFFFFF,
];
const HIDDEN_EFFECTS: [LightingEffect; 3] = [
    LightingEffect::Train,
    LightingEffect::Fireworks,
    LightingEffect::UserColor,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Overview,
    Lighting,
    Magnetism,
}

#[derive(Clone, PartialEq, Eq)]
enum StatusMessage {
    Idle,
    Saving,
    Saved,
    Failed(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum KeyboardMode {
    Lighting,
    Magnetism,
}

pub struct AjazzApplication {
    devices: Vec<KeyboardSnapshot>,
    selected_device: usize,
    active_tab: Tab,
    scanning: bool,
    status: StatusMessage,
    selected_keys: BTreeSet<usize>,
    magnetism_draft: Option<MagnetismProfile>,
    active_layout: Option<String>,
}

impl AjazzApplication {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut application = Self {
            devices: Vec::new(),
            selected_device: 0,
            active_tab: Tab::Overview,
            scanning: false,
            status: StatusMessage::Idle,
            selected_keys: BTreeSet::new(),
            magnetism_draft: None,
            active_layout: read_active_layout(),
        };
        application.refresh(cx);
        application
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.scanning = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { scan_devices() })
                .await;
            this.update(cx, |application, cx| {
                application.scanning = false;
                match result {
                    Ok(devices) => {
                        application.devices = devices;
                        application.selected_device = application
                            .selected_device
                            .min(application.devices.len().saturating_sub(1));
                        application.magnetism_draft = None;
                    }
                    Err(error) => application.status = StatusMessage::Failed(error.to_string()),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn selected_keyboard(&self) -> Option<&KeyboardSnapshot> {
        self.devices.get(self.selected_device)
    }

    fn selected_keyboard_mut(&mut self) -> Option<&mut KeyboardSnapshot> {
        self.devices.get_mut(self.selected_device)
    }

    fn apply_lighting(&mut self, settings: LightingSettings, cx: &mut Context<Self>) {
        let Some(keyboard) = self.selected_keyboard_mut() else {
            return;
        };
        let Some(control_path) = keyboard.control_path.clone() else {
            return;
        };
        keyboard.lighting = Some(settings);
        self.status = StatusMessage::Saving;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { write_lighting(&control_path, &settings) })
                .await;
            this.update(cx, |application, cx| {
                match result {
                    Ok(saved_settings) => {
                        if let Some(keyboard) = application.selected_keyboard_mut() {
                            keyboard.lighting = Some(saved_settings);
                        }
                        application.status = StatusMessage::Saved;
                    }
                    Err(error) => application.status = StatusMessage::Failed(error.to_string()),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn update_lighting(
        &mut self,
        change: impl FnOnce(&mut LightingSettings),
        cx: &mut Context<Self>,
    ) {
        let Some(mut settings) = self
            .selected_keyboard()
            .and_then(|keyboard| keyboard.lighting)
        else {
            return;
        };
        change(&mut settings);
        if settings
            .direction
            .is_some_and(|direction| !settings.effect.directions().contains(&direction))
            || (settings.direction.is_none() && !settings.effect.directions().is_empty())
        {
            settings.direction = settings.effect.directions().first().copied();
        }
        self.apply_lighting(settings, cx);
    }

    fn target_positions(&self, keyboard: &KeyboardSnapshot) -> Vec<usize> {
        if !self.selected_keys.is_empty() {
            return self.selected_keys.iter().copied().collect();
        }
        keyboard
            .matrix
            .as_ref()
            .map(|matrix| matrix.keys().map(|(position, _)| position).collect())
            .unwrap_or_default()
    }

    fn edit_magnetism(
        &mut self,
        change: impl Fn(&mut MagnetismProfile, usize),
        cx: &mut Context<Self>,
    ) {
        let Some(keyboard) = self.selected_keyboard() else {
            return;
        };
        let positions = self.target_positions(keyboard);
        let Some(mut draft) = self
            .magnetism_draft
            .clone()
            .or_else(|| keyboard.magnetism.clone())
        else {
            return;
        };
        for position in positions {
            change(&mut draft, position);
        }
        self.magnetism_draft = Some(draft);
        cx.notify();
    }

    fn adjust_travel(
        &mut self,
        parameter: TravelParameter,
        increase: bool,
        cx: &mut Context<Self>,
    ) {
        let (minimum, maximum) = parameter.allowed_range();
        self.edit_magnetism(
            move |profile, position| {
                let values = profile.travel_values_mut(parameter);
                if let Some(value) = values.get_mut(position) {
                    let adjusted = if increase {
                        value.saturating_add(TRAVEL_STEP_HUNDREDTHS)
                    } else {
                        value.saturating_sub(TRAVEL_STEP_HUNDREDTHS)
                    };
                    *value = adjusted.clamp(minimum, maximum);
                }
            },
            cx,
        );
    }

    fn set_rapid_trigger(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.edit_magnetism(
            move |profile, position| {
                if let Some(byte) = profile.key_modes.get_mut(position) {
                    let mut setting = KeyModeSetting::from_byte(*byte);
                    setting.rapid_trigger = enabled;
                    *byte = setting.to_byte();
                }
                for parameter in [
                    TravelParameter::RapidTriggerPress,
                    TravelParameter::RapidTriggerRelease,
                ] {
                    let (minimum, _) = parameter.allowed_range();
                    if let Some(value) = profile.travel_values_mut(parameter).get_mut(position)
                        && *value < minimum
                    {
                        *value = 50;
                    }
                }
            },
            cx,
        );
    }

    fn save_magnetism(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = self.magnetism_draft.clone() else {
            return;
        };
        let Some(control_path) = self
            .selected_keyboard()
            .and_then(|keyboard| keyboard.control_path.clone())
        else {
            return;
        };
        self.status = StatusMessage::Saving;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { write_magnetism(&control_path, &draft) })
                .await;
            this.update(cx, |application, cx| {
                match result {
                    Ok(saved_profile) => {
                        if let Some(keyboard) = application.selected_keyboard_mut() {
                            keyboard.magnetism = Some(saved_profile);
                        }
                        application.magnetism_draft = None;
                        application.status = StatusMessage::Saved;
                    }
                    Err(error) => application.status = StatusMessage::Failed(error.to_string()),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn toggle_key(&mut self, position: usize, cx: &mut Context<Self>) {
        if !self.selected_keys.remove(&position) {
            self.selected_keys.insert(position);
        }
        cx.notify();
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current_locale = rust_i18n::locale().to_string();
        let mut device_list = div().flex().flex_col().gap_1();
        for (index, device) in self.devices.iter().enumerate() {
            let is_selected = index == self.selected_device;
            let (kind_label, detail_label) = (connection_text(device), battery_text(device));
            device_list = device_list.child(
                div()
                    .id(SharedString::from(format!("device-{index}")))
                    .flex()
                    .flex_col()
                    .px_3()
                    .py_2()
                    .rounded_lg()
                    .cursor_pointer()
                    .when(is_selected, |row| row.bg(theme::selected_row()))
                    .hover(|row| row.bg(theme::hover_background()))
                    .on_click(cx.listener(move |application, _: &ClickEvent, _, cx| {
                        application.selected_device = index;
                        application.selected_keys.clear();
                        application.magnetism_draft = None;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme::primary_text())
                            .child(display_name(device)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme::secondary_text())
                            .child(format!("{kind_label} · {detail_label}")),
                    ),
            );
        }
        if self.devices.is_empty() && !self.scanning {
            device_list = device_list.child(
                div()
                    .text_xs()
                    .text_color(theme::secondary_text())
                    .child(t!("app.no_devices").to_string()),
            );
        }

        let mut language_row = div().flex().gap_1();
        for (code, label) in SUPPORTED_LANGUAGES {
            let is_active = current_locale == code;
            language_row = language_row.child(
                div()
                    .id(SharedString::from(format!("language-{code}")))
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .text_xs()
                    .cursor_pointer()
                    .when(is_active, |button| {
                        button.bg(theme::accent()).text_color(theme::accent_text())
                    })
                    .when(!is_active, |button| {
                        button
                            .bg(theme::card_background())
                            .text_color(theme::primary_text())
                    })
                    .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                        rust_i18n::set_locale(code);
                        cx.notify();
                    }))
                    .child(label),
            );
        }

        let mut layout_column = div().flex().flex_col().gap_1();
        for layout in LAYOUT_CHOICES {
            let is_active = self.active_layout.as_deref() == Some(layout);
            layout_column = layout_column.child(
                div()
                    .id(SharedString::from(format!("layout-{layout}")))
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .text_xs()
                    .cursor_pointer()
                    .when(is_active, |button| {
                        button.bg(theme::accent()).text_color(theme::accent_text())
                    })
                    .when(!is_active, |button| {
                        button
                            .bg(theme::card_background())
                            .text_color(theme::primary_text())
                            .hover(|button| button.bg(theme::hover_background()))
                    })
                    .on_click(cx.listener(move |application, _: &ClickEvent, _, cx| {
                        application.status = match apply_layout(layout) {
                            Ok(()) => StatusMessage::Saved,
                            Err(message) => StatusMessage::Failed(message),
                        };
                        application.active_layout = read_active_layout();
                        cx.notify();
                    }))
                    .child(t!(format!("layouts.{layout}")).to_string()),
            );
        }

        div()
            .flex()
            .flex_col()
            .justify_between()
            .w(px(260.0))
            .flex_none()
            .h_full()
            .p_4()
            .bg(theme::sidebar_background())
            .border_r_1()
            .border_color(theme::border())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_xl()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme::primary_text())
                            .child(t!("app.title").to_string()),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme::secondary_text())
                                    .child(t!("app.devices").to_string().to_uppercase()),
                            )
                            .child(button(
                                "refresh",
                                t!("app.refresh").to_string(),
                                false,
                                cx.listener(|application, _: &ClickEvent, _, cx| {
                                    application.refresh(cx)
                                }),
                            )),
                    )
                    .when(self.scanning, |column| {
                        column.child(
                            div()
                                .text_xs()
                                .text_color(theme::secondary_text())
                                .child(t!("app.scanning").to_string()),
                        )
                    })
                    .child(device_list),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme::secondary_text())
                            .child(t!("app.language").to_string()),
                    )
                    .child(language_row)
                    .child(
                        div()
                            .pt_2()
                            .text_xs()
                            .text_color(theme::secondary_text())
                            .child(t!("app.system_layout").to_string()),
                    )
                    .child(layout_column),
            )
    }

    fn render_content(&self, cx: &mut Context<Self>) -> AnyElement {
        match self.devices.get(self.selected_device) {
            Some(keyboard) if keyboard.is_configurable() => {
                self.render_keyboard_page(keyboard, cx).into_any_element()
            }
            Some(keyboard) => card()
                .child(title(t!("device.wireless_keyboard").to_string()))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme::secondary_text())
                        .child(format!(
                            "{}  ·  {}",
                            connection_text(keyboard),
                            battery_text(keyboard)
                        )),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme::primary_text())
                        .child(t!("device.wireless_only_hint").to_string()),
                )
                .into_any_element(),
            None => div()
                .text_sm()
                .text_color(theme::secondary_text())
                .child(if self.scanning {
                    t!("app.scanning").to_string()
                } else {
                    t!("app.no_devices").to_string()
                })
                .into_any_element(),
        }
    }

    fn render_keyboard_page(
        &self,
        keyboard: &KeyboardSnapshot,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut header_details = Vec::new();
        if let Some(information) = keyboard.information {
            header_details.push(
                t!(
                    "device.firmware",
                    version = format!("{:#06x}", information.firmware_version)
                )
                .to_string(),
            );
        }
        header_details.push(connection_text(keyboard));
        header_details.push(battery_text(keyboard));

        let mut tabs = div().flex().gap_2();
        for (tab, label) in [
            (Tab::Overview, t!("tabs.overview").to_string()),
            (Tab::Lighting, t!("tabs.lighting").to_string()),
            (Tab::Magnetism, t!("tabs.magnetism").to_string()),
        ] {
            let identifier = match tab {
                Tab::Overview => "tab-overview",
                Tab::Lighting => "tab-lighting",
                Tab::Magnetism => "tab-magnetism",
            };
            tabs = tabs.child(button(
                identifier,
                label,
                self.active_tab == tab,
                cx.listener(move |application, _: &ClickEvent, _, cx| {
                    application.active_tab = tab;
                    cx.notify();
                }),
            ));
        }

        let keyboard_mode = if self.active_tab == Tab::Magnetism {
            KeyboardMode::Magnetism
        } else {
            KeyboardMode::Lighting
        };

        let tab_body = match self.active_tab {
            Tab::Overview => self.render_overview(keyboard).into_any_element(),
            Tab::Lighting => self
                .render_lighting_controls(keyboard, cx)
                .into_any_element(),
            Tab::Magnetism => self
                .render_magnetism_controls(keyboard, cx)
                .into_any_element(),
        };

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_end()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(title(keyboard.name.clone()))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(theme::secondary_text())
                                    .child(header_details.join("  ·  ")),
                            ),
                    )
                    .child(tabs),
            )
            .child(self.render_keyboard(keyboard, keyboard_mode, cx))
            .when(
                keyboard.battery_percent.is_none()
                    && keyboard.charging_state == Some(ChargingState::Charging),
                |column| {
                    column.child(
                        div()
                            .text_xs()
                            .text_color(theme::secondary_text())
                            .child(t!("device.battery_hint").to_string()),
                    )
                },
            )
            .child(tab_body)
            .child(self.render_status())
    }

    fn render_status(&self) -> impl IntoElement {
        let (text, color) = match &self.status {
            StatusMessage::Idle => (String::new(), theme::secondary_text()),
            StatusMessage::Saving => (t!("app.saving").to_string(), theme::secondary_text()),
            StatusMessage::Saved => (t!("app.saved").to_string(), theme::success()),
            StatusMessage::Failed(message) => (
                t!("app.error", message = message).to_string(),
                theme::danger(),
            ),
        };
        div().text_xs().text_color(color).child(text)
    }

    fn render_keyboard(
        &self,
        keyboard: &KeyboardSnapshot,
        mode: KeyboardMode,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(layout) = keyboard.layout.as_ref() else {
            return div().into_any_element();
        };
        let profile = self
            .magnetism_draft
            .as_ref()
            .or(keyboard.magnetism.as_ref());
        let plate_width = layout.total_width() * KEY_UNIT_PIXELS + PLATE_PADDING_PIXELS * 2.0;
        let plate_height = layout.total_height() * KEY_UNIT_PIXELS + PLATE_PADDING_PIXELS * 2.0;
        let mut plate = div()
            .relative()
            .w(px(plate_width))
            .h(px(plate_height))
            .rounded_xl()
            .bg(theme::keyboard_plate())
            .shadow_lg();
        for (index, key) in layout.keys().iter().enumerate() {
            let position = keyboard
                .matrix
                .as_ref()
                .and_then(|matrix| layout.matrix_position(key, matrix));
            let is_selected =
                position.is_some_and(|position| self.selected_keys.contains(&position));
            let (fill, legend) = match mode {
                KeyboardMode::Lighting => (
                    lighting_fill(keyboard.lighting.as_ref(), key, layout.total_width()),
                    key.label.clone(),
                ),
                KeyboardMode::Magnetism => {
                    let actuation = position
                        .zip(profile)
                        .and_then(|(position, profile)| {
                            profile
                                .travel_values(TravelParameter::Actuation)
                                .get(position)
                                .copied()
                        })
                        .map(format_millimeters)
                        .unwrap_or_default();
                    let rapid_trigger = position
                        .zip(profile)
                        .and_then(|(position, profile)| profile.key_mode(position))
                        .is_some_and(|setting| setting.rapid_trigger);
                    let fill = if rapid_trigger {
                        Hsla::from(theme::accent()).opacity(0.55)
                    } else {
                        Hsla::from(theme::keycap())
                    };
                    let legend = if key.label.is_empty() {
                        actuation
                    } else {
                        format!("{}\n{}", key.label, actuation)
                    };
                    (fill, legend)
                }
            };
            let left = PLATE_PADDING_PIXELS + key.x * KEY_UNIT_PIXELS;
            let top = PLATE_PADDING_PIXELS + key.y * KEY_UNIT_PIXELS;
            let width = key.width * KEY_UNIT_PIXELS - KEY_GAP_PIXELS;
            let height = key.height * KEY_UNIT_PIXELS - KEY_GAP_PIXELS;
            let mut keycap = div()
                .id(SharedString::from(format!("key-{index}")))
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(width))
                .h(px(height))
                .rounded_md()
                .bg(fill)
                .border_2()
                .border_color(if is_selected {
                    theme::keycap_selected_border()
                } else {
                    Hsla::transparent_black()
                })
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(10.0))
                .text_color(theme::keycap_legend())
                .child(legend);
            if mode == KeyboardMode::Magnetism
                && let Some(position) = position
            {
                keycap = keycap.cursor_pointer().on_click(cx.listener(
                    move |application, _: &ClickEvent, _, cx| application.toggle_key(position, cx),
                ));
            }
            plate = plate.child(keycap);
        }
        div()
            .flex()
            .justify_center()
            .child(plate)
            .into_any_element()
    }

    fn render_overview(&self, keyboard: &KeyboardSnapshot) -> impl IntoElement {
        let mut rows: Vec<(String, String)> = Vec::new();
        if let Some(lighting) = keyboard.lighting {
            rows.push((
                t!("overview.effect").to_string(),
                effect_name(lighting.effect),
            ));
            rows.push((
                t!("overview.brightness").to_string(),
                format!("{} / {}", lighting.brightness, MAXIMUM_BRIGHTNESS),
            ));
            if lighting.effect.supports_speed() {
                rows.push((
                    t!("overview.speed").to_string(),
                    format!("{} / {}", lighting.speed, MAXIMUM_SPEED),
                ));
            }
            if lighting.effect.supports_color() {
                rows.push((
                    t!("overview.color").to_string(),
                    match lighting.color_mode {
                        ColorMode::Rainbow => t!("overview.rainbow").to_string(),
                        ColorMode::Single(color) => format!("#{color}"),
                    },
                ));
            }
            if let Some(direction) = lighting.direction {
                rows.push((
                    t!("overview.direction").to_string(),
                    t!(format!("directions.{}", direction.identifier())).to_string(),
                ));
            }
        }
        let mut grid = div().flex().flex_wrap().gap_6();
        for (label, value) in rows {
            grid = grid.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme::secondary_text())
                            .child(label),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme::primary_text())
                            .child(value),
                    ),
            );
        }
        card()
            .child(section_title(t!("overview.current_lighting").to_string()))
            .child(grid)
    }

    fn render_lighting_controls(
        &self,
        keyboard: &KeyboardSnapshot,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let Some(lighting) = keyboard.lighting else {
            return card().into_any_element();
        };

        let mut effects = div().flex().flex_wrap().gap_2();
        for effect in LightingEffect::ALL
            .into_iter()
            .filter(|effect| !HIDDEN_EFFECTS.contains(effect))
        {
            effects = effects.child(button(
                SharedString::from(format!("effect-{}", effect.identifier())),
                effect_name(effect),
                lighting.effect == effect,
                cx.listener(move |application, _: &ClickEvent, _, cx| {
                    application.update_lighting(|settings| settings.effect = effect, cx)
                }),
            ));
        }

        let mut colors = div().flex().flex_wrap().gap_2().items_center();
        colors = colors.child(button(
            "color-rainbow",
            t!("lighting.rainbow").to_string(),
            lighting.color_mode == ColorMode::Rainbow,
            cx.listener(|application, _: &ClickEvent, _, cx| {
                application.update_lighting(|settings| settings.color_mode = ColorMode::Rainbow, cx)
            }),
        ));
        for preset in COLOR_PRESETS {
            let color = RgbColor {
                red: (preset >> 16) as u8,
                green: (preset >> 8) as u8,
                blue: preset as u8,
            };
            let is_active = lighting.color_mode == ColorMode::Single(color);
            colors = colors.child(
                div()
                    .id(SharedString::from(format!("color-{preset:06x}")))
                    .size(px(28.0))
                    .rounded_full()
                    .cursor_pointer()
                    .bg(rgb(preset))
                    .border_2()
                    .border_color(if is_active {
                        Hsla::from(theme::accent())
                    } else {
                        Hsla::from(theme::border())
                    })
                    .on_click(cx.listener(move |application, _: &ClickEvent, _, cx| {
                        application.update_lighting(
                            |settings| settings.color_mode = ColorMode::Single(color),
                            cx,
                        )
                    })),
            );
        }

        let brightness_row = level_selector(
            "brightness",
            lighting.brightness,
            MAXIMUM_BRIGHTNESS,
            lighting.effect.supports_brightness(),
            cx,
            |settings, level| settings.brightness = level,
        );
        let speed_row = level_selector(
            "speed",
            lighting.speed,
            MAXIMUM_SPEED,
            lighting.effect.supports_speed(),
            cx,
            |settings, level| settings.speed = level,
        );

        let mut directions = div().flex().flex_wrap().gap_2();
        for direction in lighting.effect.directions() {
            let direction = *direction;
            directions = directions.child(button(
                SharedString::from(format!("direction-{}", direction.identifier())),
                t!(format!("directions.{}", direction.identifier())).to_string(),
                lighting.direction == Some(direction),
                cx.listener(move |application, _: &ClickEvent, _, cx| {
                    application.update_lighting(|settings| settings.direction = Some(direction), cx)
                }),
            ));
        }

        card()
            .child(section_title(t!("lighting.effects").to_string()))
            .child(effects)
            .child(section_title(t!("lighting.color").to_string()))
            .child(if lighting.effect.supports_color() {
                colors.into_any_element()
            } else {
                unavailable().into_any_element()
            })
            .child(section_title(t!("lighting.brightness").to_string()))
            .child(brightness_row)
            .child(section_title(t!("lighting.speed").to_string()))
            .child(speed_row)
            .when(!lighting.effect.directions().is_empty(), |column| {
                column
                    .child(section_title(t!("lighting.direction").to_string()))
                    .child(directions)
            })
            .into_any_element()
    }

    fn render_magnetism_controls(
        &self,
        keyboard: &KeyboardSnapshot,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let Some(profile) = self
            .magnetism_draft
            .as_ref()
            .or(keyboard.magnetism.as_ref())
        else {
            return card().into_any_element();
        };
        let positions = self.target_positions(keyboard);
        let first_position = positions.first().copied().unwrap_or_default();
        let value_of = |parameter: TravelParameter| {
            profile
                .travel_values(parameter)
                .get(first_position)
                .copied()
                .map(format_millimeters)
                .unwrap_or_default()
        };
        let rapid_trigger_enabled = profile
            .key_mode(first_position)
            .is_some_and(|setting| setting.rapid_trigger);

        let selection_text = if self.selected_keys.is_empty() {
            t!("magnetism.instructions").to_string()
        } else {
            t!("magnetism.selected", count = self.selected_keys.len()).to_string()
        };

        let travel_rows = [
            (
                TravelParameter::Actuation,
                t!("magnetism.actuation").to_string(),
            ),
            (
                TravelParameter::Release,
                t!("magnetism.release").to_string(),
            ),
            (
                TravelParameter::RapidTriggerPress,
                t!("magnetism.rapid_trigger_sensitivity").to_string(),
            ),
            (
                TravelParameter::DeadZone,
                t!("magnetism.dead_zone").to_string(),
            ),
        ];
        let mut controls = div().flex().flex_col().gap_3();
        for (parameter, label) in travel_rows {
            let identifier = parameter.identifier();
            controls = controls.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .text_color(theme::primary_text())
                            .child(label),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(button(
                                SharedString::from(format!("decrease-{identifier}")),
                                "−".to_owned(),
                                false,
                                cx.listener(move |application, _: &ClickEvent, _, cx| {
                                    application.adjust_travel(parameter, false, cx);
                                    if parameter == TravelParameter::RapidTriggerPress {
                                        application.adjust_travel(
                                            TravelParameter::RapidTriggerRelease,
                                            false,
                                            cx,
                                        );
                                    }
                                }),
                            ))
                            .child(
                                div()
                                    .w(px(80.0))
                                    .text_center()
                                    .text_sm()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child(
                                        t!("magnetism.millimeters", value = value_of(parameter))
                                            .to_string(),
                                    ),
                            )
                            .child(button(
                                SharedString::from(format!("increase-{identifier}")),
                                "+".to_owned(),
                                false,
                                cx.listener(move |application, _: &ClickEvent, _, cx| {
                                    application.adjust_travel(parameter, true, cx);
                                    if parameter == TravelParameter::RapidTriggerPress {
                                        application.adjust_travel(
                                            TravelParameter::RapidTriggerRelease,
                                            true,
                                            cx,
                                        );
                                    }
                                }),
                            )),
                    ),
            );
        }
        controls = controls.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .text_color(theme::primary_text())
                        .child(t!("magnetism.rapid_trigger").to_string()),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(button(
                            "rapid-trigger-on",
                            t!("magnetism.enable").to_string(),
                            rapid_trigger_enabled,
                            cx.listener(|application, _: &ClickEvent, _, cx| {
                                application.set_rapid_trigger(true, cx)
                            }),
                        ))
                        .child(button(
                            "rapid-trigger-off",
                            t!("magnetism.disable").to_string(),
                            !rapid_trigger_enabled,
                            cx.listener(|application, _: &ClickEvent, _, cx| {
                                application.set_rapid_trigger(false, cx)
                            }),
                        )),
                ),
        );

        let has_draft = self.magnetism_draft.is_some();
        card()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_sm()
                            .text_color(theme::secondary_text())
                            .child(selection_text),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(button(
                                "select-all",
                                t!("magnetism.select_all").to_string(),
                                false,
                                cx.listener(|application, _: &ClickEvent, _, cx| {
                                    if let Some(keyboard) = application.selected_keyboard() {
                                        let positions: Vec<usize> = keyboard
                                            .matrix
                                            .as_ref()
                                            .map(|matrix| {
                                                matrix
                                                    .keys()
                                                    .map(|(position, _)| position)
                                                    .collect()
                                            })
                                            .unwrap_or_default();
                                        application.selected_keys = positions.into_iter().collect();
                                    }
                                    cx.notify();
                                }),
                            ))
                            .child(button(
                                "clear-selection",
                                t!("magnetism.clear_selection").to_string(),
                                false,
                                cx.listener(|application, _: &ClickEvent, _, cx| {
                                    application.selected_keys.clear();
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .child(controls)
            .when(has_draft, |column| {
                column.child(
                    div()
                        .flex()
                        .justify_end()
                        .gap_2()
                        .child(button(
                            "discard-magnetism",
                            t!("magnetism.discard").to_string(),
                            false,
                            cx.listener(|application, _: &ClickEvent, _, cx| {
                                application.magnetism_draft = None;
                                cx.notify();
                            }),
                        ))
                        .child(button(
                            "save-magnetism",
                            t!("magnetism.save").to_string(),
                            true,
                            cx.listener(|application, _: &ClickEvent, _, cx| {
                                application.save_magnetism(cx)
                            }),
                        )),
                )
            })
            .into_any_element()
    }
}

impl Render for AjazzApplication {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size_full()
            .bg(theme::window_background())
            .text_color(theme::primary_text())
            .child(self.render_sidebar(cx))
            .child(
                div()
                    .id("content")
                    .flex_1()
                    .min_w(px(0.0))
                    .h_full()
                    .overflow_y_scroll()
                    .p_6()
                    .child(self.render_content(cx)),
            )
    }
}

fn display_name(keyboard: &KeyboardSnapshot) -> String {
    if keyboard.is_configurable() {
        keyboard.name.clone()
    } else {
        t!("device.wireless_keyboard").to_string()
    }
}

fn connection_text(keyboard: &KeyboardSnapshot) -> String {
    match keyboard.connection {
        ConnectionMode::Cable => t!("device.connection_cable").to_string(),
        ConnectionMode::CableAndWireless => t!("device.connection_cable_and_wireless").to_string(),
        ConnectionMode::Wireless if keyboard.wireless_link_ready => {
            t!("device.connection_wireless").to_string()
        }
        ConnectionMode::Wireless => t!("device.connection_wireless_waiting").to_string(),
    }
}

fn battery_text(keyboard: &KeyboardSnapshot) -> String {
    match (keyboard.charging_state, keyboard.battery_percent) {
        (Some(ChargingState::Charging), Some(percent)) => {
            t!("device.charging_with_percent", percent = percent).to_string()
        }
        (Some(ChargingState::Charging), None) => t!("device.charging").to_string(),
        (Some(ChargingState::Full), _) => t!("device.fully_charged").to_string(),
        (_, Some(percent)) => t!("device.battery", percent = percent).to_string(),
        (_, None) => t!("device.battery_unknown").to_string(),
    }
}

fn effect_name(effect: LightingEffect) -> String {
    t!(format!("effects.{}", effect.identifier())).to_string()
}

fn lighting_fill(settings: Option<&LightingSettings>, key: &PhysicalKey, total_width: f32) -> Hsla {
    let base = Hsla::from(theme::keycap());
    let Some(settings) = settings else {
        return base;
    };
    if settings.effect == LightingEffect::Off {
        return base;
    }
    let intensity = 0.35 + 0.65 * f32::from(settings.brightness) / f32::from(MAXIMUM_BRIGHTNESS);
    let uses_rainbow =
        !settings.effect.supports_color() || settings.color_mode == ColorMode::Rainbow;
    if uses_rainbow {
        let hue = ((key.x + key.width / 2.0) / total_width).clamp(0.0, 1.0);
        return hsla(hue, 0.85, 0.30 + 0.25 * intensity, 1.0);
    }
    let ColorMode::Single(color) = settings.color_mode else {
        return base;
    };
    let mut fill = Hsla::from(rgb((u32::from(color.red) << 16)
        | (u32::from(color.green) << 8)
        | u32::from(color.blue)));
    fill.l = (fill.l * (0.55 + 0.45 * intensity)).min(0.62);
    fill
}

fn card() -> gpui::Div {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_3()
        .p_5()
        .rounded_xl()
        .bg(theme::card_background())
        .border_1()
        .border_color(theme::border())
}

fn title(text: String) -> impl IntoElement {
    div()
        .text_2xl()
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(theme::primary_text())
        .child(text)
}

fn section_title(text: String) -> impl IntoElement {
    div()
        .text_sm()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme::primary_text())
        .child(text)
}

fn unavailable() -> impl IntoElement {
    div()
        .text_xs()
        .text_color(theme::secondary_text())
        .child(t!("lighting.not_available").to_string())
}

fn button(
    identifier: impl Into<SharedString>,
    label: String,
    is_active: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(identifier.into())
        .px_3()
        .py_1()
        .rounded_md()
        .text_sm()
        .cursor_pointer()
        .border_1()
        .border_color(theme::border())
        .when(is_active, |element| {
            element.bg(theme::accent()).text_color(theme::accent_text())
        })
        .when(!is_active, |element| {
            element
                .bg(theme::card_background())
                .text_color(theme::primary_text())
                .hover(|element| element.bg(theme::hover_background()))
        })
        .on_click(on_click)
        .child(label)
}

fn level_selector(
    name: &'static str,
    current: u8,
    maximum: u8,
    enabled: bool,
    cx: &mut Context<AjazzApplication>,
    change: fn(&mut LightingSettings, u8),
) -> AnyElement {
    if !enabled {
        return unavailable().into_any_element();
    }
    let mut row = div().flex().gap_2();
    for level in 0..=maximum {
        row = row.child(button(
            SharedString::from(format!("{name}-{level}")),
            level.to_string(),
            current == level,
            cx.listener(move |application, _: &ClickEvent, _, cx| {
                application.update_lighting(|settings| change(settings, level), cx)
            }),
        ));
    }
    row.into_any_element()
}
